//! A page's questions answered where they are written (card 1237), as plain
//! text: the `decide` blocks of a page's Markdown, the question each stands
//! under, its choices and who may answer it, and the id it is known by. The
//! same table of cases is read by the client (`crates/kernel/tests/cases/decidecases.json`,
//! the classic client's `src/decide.ts`).
//!
//! ````text
//! Should a change to a blueprint restart what runs on it?
//!
//! ```decide
//! Make the change | Restarting is fine
//! asks: @scout
//! ```
//! ````
//!
//! **The block** is a fenced block whose language is `decide`. Its lines are
//! its choices, two to as many as the factory's setting `decide.most` says
//! (100 where nobody says, card 1479), split by `|` (or one a line), each
//! offered once, and five keys of its own, each in small letters: `group:`
//! (the choices after it, to the next, are under that heading), `name:` (letters, digits, `-` and `_`),
//! `asks:` (whoever is told of an answer, beside the page's maker: `@name`,
//! a name, or an actor, with commas between), `who:` (`people`, the
//! usual: an agent never answers for a person; `agents`; or `anyone`) and
//! `many:` (`yes`: several of its choices are one answer; `no`, the usual).
//!
//! The same block is a question in a channel's message (card 1372,
//! `talk::decided`), read from the message's words as from a page's, its
//! answers kept beside the message.
//!
//! **Its question** is the text of the block just above it, as the page
//! reads it: a paragraph, a heading or a list item, its marks of Markdown
//! taken off. Nothing above it is none. A block in a tab of a tabs block
//! (card 1275) is the page's as any other, its question read in its tab;
//! the tabs' marks are an edge no question is read across.
//!
//! **Its id** is its `name`, where it says one; otherwise its question,
//! written small (its first [`ID_WORDS`] words of letters and digits, joined
//! by `-`), or `decide` where it has none. A second block of an id already
//! taken on the page is that id and `-2`, and so on. So an answer stays with
//! its question whatever is written above or below it; changing the words of
//! the question itself makes it another question, which a `name` keeps.
//!
//! **The answer** is kept beside the page by its id, never in the Markdown
//! (the `topics` crate, `topic_decided`): an answer is not an edit, and
//! races no one writing the page.

use super::tabs::Seen;

/// The language of the block.
pub const DECIDE: &str = "decide";
/// What a tabs block's marks are read as here: a rule across the page, which is no question and ends one.
const TABS_EDGE: &str = "---";
/// The fewest choices a block offers. The most is the factory's setting ([`Limits`]).
pub const FEWEST: usize = 2;
/// The longest a choice, a name and a comment are, in characters.
pub const LONGEST_CHOICE: usize = 80;
pub const LONGEST_NAME: usize = 40;
pub const LONGEST_COMMENT: usize = 2000;
/// How many words of a question its id is made of.
pub const ID_WORDS: usize = 8;
/// Who may answer a block: people only (the usual), agents only, or anybody.
pub const WHO: &[&str] = &["people", "agents", "anyone"];
/// What `many:` says: several choices are one answer, or one is (the usual). Said with nothing after it, it is `yes`.
pub const MANY: &[&str] = &["yes", "no"];
/// What the choices of one answer are kept and said between, where it has several: a `|` is in no choice's words.
pub const BETWEEN: &str = " | ";

/// What the factory says of its questions (card 1479), kept as its settings `decide.most`, `decide.find_after` and
/// `decide.group_after`: the most choices a block offers, past how many its choices are drawn with a box to find one by
/// its words, and past how many choices under no heading the conductor suggests headings to the agent that asked
/// (card 1480).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub most: usize,
    pub find_after: usize,
    pub group_after: usize,
}

/// Each setting of the factory's questions: its name, what it is where nobody says, the least and the most it may be,
/// and what it is for.
pub const SETTINGS: &[(&str, usize, usize, usize, &str)] = &[
    (
        "most",
        100,
        FEWEST,
        1000,
        "The most choices a question's block offers; one that offers more is not answered.",
    ),
    (
        "find_after",
        12,
        0,
        1000,
        "Past how many choices a question is drawn with a box to find one by its words; 0 draws it on every question.",
    ),
    (
        "group_after",
        10,
        0,
        1000,
        "Past how many choices under no heading the conductor suggests to an agent that asked that it put them under \
         headings (`group:`); 0 suggests nothing.",
    ),
];

impl Default for Limits {
    fn default() -> Limits {
        Limits { most: SETTINGS[0].1, find_after: SETTINGS[1].1, group_after: SETTINGS[2].1 }
    }
}

impl Limits {
    /// The settings as they are kept (each by its name, a whole number), where anything was said; or why not.
    pub fn read(said: &serde_json::Map<String, serde_json::Value>) -> Result<Limits, String> {
        let mut limits = Limits::default();
        for (name, value) in said {
            let Some((_, _, least, most, _)) = SETTINGS.iter().find(|one| one.0 == name) else {
                return Err(format!(
                    "`decide.{name}` is no setting of the factory's questions: they are {}",
                    SETTINGS.iter().map(|one| format!("`decide.{}`", one.0)).collect::<Vec<_>>().join(", ")
                ));
            };
            let number = value
                .as_u64()
                .or_else(|| value.as_str().and_then(|said| said.trim().parse().ok()))
                .map(|number| number as usize)
                .filter(|number| (*least..=*most).contains(number))
                .ok_or_else(|| {
                    format!("`decide.{name}` is a whole number from {least} to {most}; {value} is not")
                })?;
            match name.as_str() {
                "most" => limits.most = number,
                "find_after" => limits.find_after = number,
                _ => limits.group_after = number,
            }
        }
        Ok(limits)
    }

    /// What is kept once `changes` are made over `kept`: each by its name, one given null going back to its default.
    pub fn changed(
        kept: &serde_json::Map<String, serde_json::Value>,
        changes: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<serde_json::Map<String, serde_json::Value>, String> {
        let mut now = kept.clone();
        for (name, value) in changes {
            let name = name.strip_prefix("decide.").unwrap_or(name).to_string();
            match value.is_null() {
                true => now.remove(&name),
                false => now.insert(name, value.clone()),
            };
        }
        Limits::read(&now)?;
        Ok(now)
    }

    /// Each setting as it is now, with its default, its bounds and what it is for.
    pub fn shown(&self) -> serde_json::Value {
        let now = [self.most, self.find_after, self.group_after];
        let all: Vec<serde_json::Value> = SETTINGS
            .iter()
            .zip(now)
            .map(|((name, default, least, most, sentence), value)| {
                serde_json::json!({
                    "name": format!("decide.{name}"), "value": value, "default": default, "least": least,
                    "most": most, "sentence": sentence,
                })
            })
            .collect();
        serde_json::Value::Array(all)
    }
}

/// How many of a block's choices stand under no heading (`group:`).
pub fn ungrouped(block: &Decide) -> usize {
    block.choices.iter().filter(|one| !block.groups.iter().any(|group| group.choices.contains(one))).count()
}

/// A heading a block's choices are put under (`group:`), and its choices in the order they stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub choices: Vec<String>,
}

/// A `decide` block of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decide {
    /// The id it is known by on its page.
    pub id: String,
    /// The question it stands under, as the page reads it: empty where nothing is above it.
    pub question: String,
    /// Its choices, as they are written, every group's in the order they stand.
    pub choices: Vec<String>,
    /// The headings its choices are put under, where it says any (`group:`): a choice before the first is under none.
    pub groups: Vec<Group>,
    /// Who is told of an answer beside the page's maker, each as it is written.
    pub asks: Vec<String>,
    /// Who may answer it: one of [`WHO`].
    pub who: String,
    /// Whether an answer is several of its choices (`many: yes`), not one.
    pub many: bool,
    /// Why it cannot be answered as it is written, where it cannot: too few or too many choices, a word it does not
    /// know.
    pub wrong: Option<String>,
}

impl Decide {
    /// The choice `asked` names: one of its choices, whatever its capitals, by its words or by its group's and its
    /// words (`Colour/Red`), or its number from 1; or why not.
    pub fn choice(&self, asked: &str) -> Result<String, String> {
        let asked = asked.trim();
        let by_number = asked.parse::<usize>().ok().and_then(|nth| self.choices.get(nth.checked_sub(1)?));
        let by_words = self.choices.iter().find(|one| one.to_lowercase() == asked.to_lowercase());
        let by_group = asked.split_once('/').and_then(|(group, words)| {
            let group =
                self.groups.iter().find(|one| one.name.to_lowercase() == group.trim().to_lowercase())?;
            group.choices.iter().find(|one| one.to_lowercase() == words.trim().to_lowercase())
        });
        by_words.or(by_group).or(by_number).cloned().ok_or_else(|| {
            format!(
                "`{asked}` is no choice of `{}`: its choices are {}",
                self.id,
                self.choices.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ")
            )
        })
    }

    /// The choices `asked` names, each as [`Decide::choice`] reads one and in the block's order, once each: one, or
    /// where the block says `many`, one or more. A word asked may hold several split by `|`; or why not.
    pub fn chosen(&self, asked: &[String]) -> Result<Vec<String>, String> {
        let words: Vec<&str> = asked
            .iter()
            .flat_map(|one| one.split('|'))
            .map(str::trim)
            .filter(|one| !one.is_empty())
            .collect();
        let mut named = Vec::new();
        for word in words {
            let one = self.choice(word)?;
            if !named.contains(&one) {
                named.push(one);
            }
        }
        if named.is_empty() {
            return Err(format!("say one of `{}`'s choices", self.id));
        }
        if named.len() > 1 && !self.many {
            return Err(format!(
                "`{}` takes one choice; {} were asked. Write `many: yes` in the block where several are one answer.",
                self.id,
                named.len()
            ));
        }
        Ok(self.choices.iter().filter(|one| named.contains(one)).cloned().collect())
    }

    /// The choices an answer kept as `kept` holds that are still among the block's, or none where any is not (its
    /// words changed since): an answer is its choices whole, or no answer of the block as it is now.
    pub fn still(&self, kept: &str) -> Option<Vec<String>> {
        let chosen = chosen_of(kept);
        let all = !chosen.is_empty() && chosen.iter().all(|one| self.choices.contains(one));
        all.then_some(chosen)
    }
}

/// The choices a request's `choice` names: its words or its number, or a list of either; none where it says none.
pub fn asked_choices(choice: Option<&serde_json::Value>) -> Vec<String> {
    use serde_json::Value;
    let one = |value: &Value| match value {
        Value::Number(number) => Some(number.to_string()),
        Value::String(words) => Some(words.clone()),
        _ => None,
    };
    match choice {
        Some(Value::Array(all)) => all.iter().filter_map(one).collect(),
        Some(value) => one(value).into_iter().collect(),
        None => Vec::new(),
    }
}

/// What the choices of one answer are kept as: their words, between [`BETWEEN`]; one choice is its words alone.
pub fn kept_as(chosen: &[String]) -> String {
    chosen.join(BETWEEN)
}

/// The choices an answer was kept as, read back.
pub fn chosen_of(kept: &str) -> Vec<String> {
    kept.split('|').map(str::trim).filter(|one| !one.is_empty()).map(str::to_string).collect()
}

/// Why `by` may not answer `block`, where they may not: an agent one for people, a person one for agents, and
/// anybody else one for either. A comment with no choice (`choosing` false) answers nothing, so a person or an agent
/// may say one under any block: an agent a block asks replies there, and never chooses for a person (card 1290).
/// Asked first, before anything else is: a page's question and a message's are held to it alike.
pub fn refused(block: &Decide, person: bool, agent: bool, choosing: bool) -> Option<String> {
    if !choosing && (person || agent) {
        return None;
    }
    match block.who.as_str() {
        "people" if !person => Some(format!(
            "`{}` is answered by people: an agent never answers for a person. Ask a person to answer it, or write \
             `who: anyone` in the block where an agent's answer is wanted.",
            block.id
        )),
        "agents" if !agent => {
            Some(format!("`{}` is answered by agents (`who: agents` in the block).", block.id))
        }
        "anyone" if !person && !agent => Some(format!("`{}` is answered by a person or an agent.", block.id)),
        _ => None,
    }
}

/// What an answer asked says of itself, held to what one takes: its comment, trimmed, where it says one; or why it is
/// no answer (neither a choice nor a comment, or a comment too long).
pub fn asked(choosing: bool, comment: Option<&str>) -> Result<Option<String>, String> {
    let comment = comment.map(str::trim).filter(|comment| !comment.is_empty());
    if !choosing && comment.is_none() {
        return Err("Say a `choice`, a `comment`, or both.".to_string());
    }
    if comment.is_some_and(|comment| comment.chars().count() > LONGEST_COMMENT) {
        return Err(format!("A comment on a question is {LONGEST_COMMENT} characters at most."));
    }
    Ok(comment.map(str::to_string))
}

/// Every `decide` block of `markdown`, in the order they stand, each with its id, held to what the factory says
/// where nobody has said otherwise ([`Limits::default`]).
pub fn decides(markdown: &str) -> Vec<Decide> {
    decides_within(markdown, Limits::default().most)
}

/// The same, a block held to offering `most` choices at most (the factory's `decide.most`).
pub fn decides_within(markdown: &str, most: usize) -> Vec<Decide> {
    let mut found: Vec<Decide> = Vec::new();
    let mut taken: Vec<String> = Vec::new();
    // A tabs block's lines are the page's words (`super::tabs`, card 1275): its marks are read as an edge in their
    // place, which no question is read across, so that a block in a tab is found as any other is, in the order the
    // page stands, and one just after the tabs has none above it, as the client reads it (`decidesIn`).
    let lines: Vec<&str> = super::tabs::seen(markdown, usize::MAX)
        .into_iter()
        .map(|(line, seen)| if matches!(seen, Seen::TabsOpen | Seen::TabsClose) { TABS_EDGE } else { line })
        .collect();
    let mut at = 0;
    while at < lines.len() {
        let line = unquoted(lines[at]).trim_start();
        let Some((mark, long, info)) = fence_of(line) else {
            at += 1;
            continue;
        };
        let mut inside = Vec::new();
        let mut end = at + 1;
        while end < lines.len() {
            let closing = unquoted(lines[end]).trim();
            if fence_of(closing)
                .is_some_and(|(one, length, rest)| one == mark && length >= long && rest.is_empty())
            {
                break;
            }
            inside.push(lines[end]);
            end += 1;
        }
        if info.split_whitespace().next().is_some_and(|word| word.eq_ignore_ascii_case(DECIDE)) {
            let question = question_above(&lines[..at]);
            let mut block = read(&inside, question, most);
            block.id = unique(&block.id, &taken);
            taken.push(block.id.clone());
            found.push(block);
        }
        at = end + 1;
    }
    found
}

/// The block `id` names in `markdown`, or why there is none.
pub fn decide_of(markdown: &str, id: &str) -> Result<Decide, String> {
    decide_of_within(markdown, id, Limits::default().most)
}

/// The same, a block held to offering `most` choices at most.
pub fn decide_of_within(markdown: &str, id: &str, most: usize) -> Result<Decide, String> {
    let all = decides_within(markdown, most);
    match all.iter().find(|one| one.id == id) {
        Some(one) => Ok(one.clone()),
        None if all.is_empty() => Err(format!("the page has no `{DECIDE}` block, so `{id}` is none")),
        None => Err(format!(
            "the page has no `{DECIDE}` block `{id}`: its blocks are {}",
            all.iter().map(|one| format!("`{}`", one.id)).collect::<Vec<_>>().join(", ")
        )),
    }
}

/// A block read from its lines, its id made of its name or its question.
fn read(inside: &[&str], question: String, most: usize) -> Decide {
    let (mut choices, mut asks, mut who, mut name, mut wrong) = (Vec::new(), Vec::new(), None, None, None);
    let mut many: Option<String> = None;
    let mut groups: Vec<Group> = Vec::new();
    for line in inside.iter().map(|line| unquoted(line).trim()).filter(|line| !line.is_empty()) {
        // A key of the block's own, before its first colon: what is no key is words of its choices.
        let keyed = line.find(':').map(|at| (line[..at].trim(), line[at + 1..].trim()));
        match keyed {
            Some(("name", value)) => name = Some(value.to_string()),
            Some(("asks", value)) => {
                asks.extend(value.split(',').map(str::trim).filter(|one| !one.is_empty()).map(str::to_string))
            }
            Some(("who", value)) => who = Some(value.to_string()),
            Some(("many", value)) => many = Some(value.to_string()),
            Some(("group", value)) => groups.push(Group { name: value.to_string(), choices: Vec::new() }),
            _ => {
                let more: Vec<String> = line
                    .split('|')
                    .map(str::trim)
                    .filter(|one| !one.is_empty())
                    .map(str::to_string)
                    .collect();
                if let Some(group) = groups.last_mut() {
                    group.choices.extend(more.iter().cloned());
                }
                choices.extend(more);
            }
        }
    }
    let who = who.unwrap_or_else(|| WHO[0].to_string());
    if !WHO.contains(&who.as_str()) {
        wrong = Some(format!("`who: {who}` is none of {}", WHO.join(", ")));
    }
    let many = many.map(|said| if said.is_empty() { MANY[0].to_string() } else { said });
    if let Some(said) = many.as_deref().filter(|said| !MANY.contains(said)) {
        wrong = Some(format!("`many: {said}` is none of {}", MANY.join(", ")));
    }
    let many = many.as_deref() == Some(MANY[0]);
    if let Some(group) = groups.iter().find(|one| one.name.is_empty() || one.choices.is_empty()) {
        wrong = Some(match group.name.is_empty() {
            true => "a `group:` names its heading, such as `group: Colour`".to_string(),
            false => {
                format!("`group: {}` offers no choices: write its choices on the lines after it", group.name)
            }
        });
    }
    if let Some(long) = groups.iter().find(|one| one.name.chars().count() > LONGEST_CHOICE) {
        wrong = Some(format!(
            "a group's heading is {LONGEST_CHOICE} characters at most; `{}` is longer",
            long.name
        ));
    }
    let twice = choices
        .iter()
        .enumerate()
        .find(|(at, one)| choices[..*at].iter().any(|before| before.to_lowercase() == one.to_lowercase()));
    if let Some((_, twice)) = twice {
        wrong = Some(format!(
            "`{twice}` is offered twice: each choice is offered once, whatever group it is under"
        ));
    }
    if choices.len() < FEWEST || choices.len() > most {
        wrong = Some(format!(
            "a `{DECIDE}` block offers {FEWEST} to {most} choices, split by `|`; this one offers {}. The most is the \
             factory's setting `decide.most`",
            choices.len()
        ));
    }
    if let Some(long) = choices.iter().find(|one| one.chars().count() > LONGEST_CHOICE) {
        wrong = Some(format!("a choice is {LONGEST_CHOICE} characters at most; `{long}` is longer"));
    }
    let named = name.filter(|name| name_ok(name));
    let id = named.unwrap_or_else(|| slug(&question));
    Decide { id, question, choices, groups, asks, who, many, wrong }
}

/// Whether `name` may name a block: letters, digits, `-` and `_`, [`LONGEST_NAME`] at most.
pub fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= LONGEST_NAME
        && name.chars().all(|one| one.is_ascii_alphanumeric() || one == '-' || one == '_')
}

/// The id a question gives a block: its first words of letters and digits, small, joined by `-`; `decide` for none.
pub fn slug(question: &str) -> String {
    let words: Vec<String> = question
        .split(|one: char| !one.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .take(ID_WORDS)
        .map(str::to_lowercase)
        .collect();
    if words.is_empty() { DECIDE.to_string() } else { words.join("-") }
}

/// `id`, or `id-2`, `id-3`… where the page has a block of it already.
fn unique(id: &str, taken: &[String]) -> String {
    if !taken.iter().any(|one| one == id) {
        return id.to_string();
    }
    (2..).map(|nth| format!("{id}-{nth}")).find(|one| !taken.contains(one)).unwrap_or_default()
}

/// A line with the marks of the quotations it is in taken off.
fn unquoted(line: &str) -> &str {
    let mut rest = line;
    while let Some(after) = rest.trim_start().strip_prefix('>') {
        rest = after.strip_prefix(' ').unwrap_or(after);
    }
    rest
}

/// The fence a line (its inset taken off) opens or closes: its letter, how many, and what is said after it.
fn fence_of(line: &str) -> Option<(char, usize, &str)> {
    let mark = line.chars().next().filter(|one| *one == '`' || *one == '~')?;
    let long = line.chars().take_while(|one| *one == mark).count();
    let rest = line[long..].trim();
    // A fence of backticks names no backtick after it: that is a line of code spans.
    (long >= 3 && !(mark == '`' && rest.contains('`'))).then_some((mark, long, rest))
}

/// The text of the block just above a fence, as the page reads it: the lines of its paragraph, back to a blank line,
/// a heading, a list item's first line or another block's fence, each with its marks taken off.
fn question_above(lines: &[&str]) -> String {
    let mut kept: Vec<String> = Vec::new();
    for line in lines.iter().rev().map(|line| unquoted(line)) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if kept.is_empty() {
                continue;
            }
            break;
        }
        // A block of code or a rule above it is no question.
        if fence_of(trimmed).is_some() || rule(trimmed) {
            if kept.is_empty() {
                return String::new();
            }
            break;
        }
        if let Some(heading) = heading_of(trimmed) {
            if kept.is_empty() {
                kept.push(heading.to_string());
            }
            break;
        }
        if let Some(item) = item_of(trimmed) {
            kept.push(item.to_string());
            break;
        }
        kept.push(trimmed.to_string());
    }
    kept.reverse();
    plain(&kept.join(" "))
}

/// Whether a line is a rule across the page: three or more of one of `-`, `*` and `_`, and spaces.
fn rule(line: &str) -> bool {
    let marks: Vec<char> = line.chars().filter(|one| !one.is_whitespace()).collect();
    marks.len() >= 3 && ['-', '*', '_'].iter().any(|mark| marks.iter().all(|one| one == mark))
}

/// A heading's words, where the line is one.
fn heading_of(line: &str) -> Option<&str> {
    let hashes = line.chars().take_while(|one| *one == '#').count();
    let rest = &line[hashes..];
    (1..=6).contains(&hashes).then_some(())?;
    (rest.is_empty() || rest.starts_with(' ')).then(|| rest.trim().trim_end_matches('#').trim())
}

/// A list item's words, where the line begins one: after `-`, `*`, `+`, or a number and `.` or `)`, and a box of a
/// task list.
fn item_of(line: &str) -> Option<&str> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let rest = match line.chars().next()? {
        '-' | '*' | '+' => &line[1..],
        _ if (1..=9).contains(&digits) => line[digits..].strip_prefix(['.', ')'])?,
        _ => return None,
    };
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let rest = rest.trim_start();
    let task = ["[ ] ", "[x] ", "[X] "].iter().find_map(|box_| rest.strip_prefix(box_));
    Some(task.unwrap_or(rest).trim())
}

/// Words as the page reads them: a link or a picture's address, a footnote's marker and the marks round code and
/// emphasis taken off.
pub fn plain(words: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = words.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        let one = chars[at];
        // A footnote's marker is drawn as its number, which is no word of the question.
        if one == '['
            && chars.get(at + 1) == Some(&'^')
            && let Some(close) = chars[at..].iter().position(|one| *one == ']')
        {
            at += close + 1;
            continue;
        }
        // A link's or a picture's address is not read: its words are; a picture has none.
        if one == ']'
            && chars.get(at + 1) == Some(&'(')
            && let Some(close) = chars[at + 1..].iter().position(|one| *one == ')')
        {
            at += close + 2;
            continue;
        }
        if one == '!' && chars.get(at + 1) == Some(&'[') {
            let alt_end = chars[at..].iter().position(|one| *one == ']');
            if let Some(end) = alt_end.filter(|end| chars.get(at + end + 1) == Some(&'(')) {
                at += end;
                continue;
            }
        }
        if !matches!(one, '[' | ']' | '*' | '_' | '`' | '\\' | '~') {
            out.push(one);
        }
        at += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What an answer said, in a line for whoever is told of it: `Ada chose Yes on <question> in <page>`, with what they
/// commented after it. Several choices are said as `Yes | No`, as they are kept ([`kept_as`]); `page` is where the
/// question is: a page's title, or a channel as `#name`.
pub fn said(who: &str, choice: Option<&str>, comment: Option<&str>, question: &str, page: &str) -> String {
    let on = if question.is_empty() { "a question".to_string() } else { format!("“{question}”") };
    let did = match choice {
        Some(choice) => format!("{who} chose {choice} on {on} in {page}"),
        None => format!("{who} commented on {on} in {page}"),
    };
    match comment.map(str::trim).filter(|comment| !comment.is_empty()) {
        Some(comment) => format!("{did}: {comment}"),
        None => did,
    }
}
