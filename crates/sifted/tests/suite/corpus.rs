//! A factory's worth of things to be found, the same every run (card 1299):
//! five projects and some 7,400 entries of every kind the factory indexes
//! (source files up to 100 KB, documents with headings, topics and what
//! was said on them, cards with labels, messages in channels, records),
//! with projects, channels, people, agents and runs to be found by their
//! names; and, among them, the entries the measuring set's queries are to
//! find first (`golden`).
//!
//! Every word is drawn from a fixed seed, so a change to what is found is
//! a change to the engine, never to the corpus. The filler is written in
//! words a factory says (`COMMON`, `search` and `research` among them, so
//! that a query for them has many to rank) and in made-up ones, which
//! never begin with `s`, `a` or `c` and never hold `sea` or `arch`: what
//! the short and part-of-a-word queries find beyond the common words is
//! what was planted for them.

use serde_json::{Map, Value, json};
use sifted::index::Entry;
use sifted::named::Named;

pub const DAY: i64 = 86_400_000;
const SEED: u64 = 1299;
pub const PROJECTS: &[&str] = &["shop", "atlas", "harbor", "quarry", "meadow"];
/// The project being looked at, where a query says one (Q18).
pub const HERE: &str = "atlas";
/// A channel the restricted reader is not in.
pub const PRIVATE: &str = "leads";
/// Projects the restricted reader does not open.
pub const UNOPENED: &[&str] = &["quarry", "meadow"];

const FILES: usize = 400;
const DOCUMENTS: usize = 900;
const TOPICS: usize = 400;
const REPLIES: usize = 1_200;
const CARDS: usize = 1_800;
const MESSAGES: usize = 2_000;
const RECORDS: usize = 600;
/// Cards of other projects than [`HERE`], labelled urgent and changed this
/// week, that say `search` more than the golden one does (Q18).
const URGENT_DECOYS: usize = 70;

/// What each query of the set is to find first, by reference.
pub mod golden {
    pub const SEARCH: &str = "file:atlas/docs/search.md";
    pub const INDEX: &str = "file:atlas/docs/search-index.md";
    pub const APART: &str = "file:harbor/docs/notes-kept.md";
    pub const TRIGRAM: &str = "file:atlas/docs/trigrams.md";
    pub const SEA: &str = "file:meadow/docs/sea.md";
    pub const RARE_CARD: &str = "item:quarry-1777";
    pub const RARE_FILE: &str = "file:quarry/src/boot/started.rs";
    pub const VOCAB: &str = "file:atlas/docs/typos.md";
    pub const CJK: &str = "file:meadow/docs/kensaku.md";
    pub const CJK_MESSAGE: &str = "msg:meadow/m-kensaku";
    pub const TOPIC: &str = "row:topic-search";
    pub const TOPIC_REPLY: &str = "row:topic-search/r5";
    pub const FILE: &str = "file:atlas/crates/search/src/finding.rs";
    pub const CARD: &str = "item:atlas-12";
    pub const MESSAGE: &str = "msg:general/m-search";
    pub const PRIVATE_MESSAGE: &str = "msg:leads/m-search";
    pub const URGENT: &str = "item:atlas-40";
}

/// Words a factory says, the most said first.
const COMMON: &[&str] = &[
    "the",
    "a",
    "to",
    "of",
    "and",
    "is",
    "in",
    "it",
    "that",
    "for",
    "on",
    "with",
    "as",
    "be",
    "at",
    "by",
    "this",
    "are",
    "from",
    "or",
    "an",
    "not",
    "but",
    "when",
    "which",
    "all",
    "one",
    "can",
    "each",
    "if",
    "more",
    "its",
    "after",
    "before",
    "new",
    "now",
    "work",
    "card",
    "board",
    "agent",
    "project",
    "review",
    "merge",
    "branch",
    "commit",
    "build",
    "test",
    "table",
    "record",
    "page",
    "channel",
    "message",
    "file",
    "document",
    "topic",
    "reply",
    "deploy",
    "release",
    "pipeline",
    "worker",
    "fleet",
    "stage",
    "ticket",
    "search",
    "index",
    "session",
    "server",
    "settings",
    "select",
    "send",
    "set",
    "service",
    "second",
    "seen",
    "several",
    "searched",
    "searching",
    "query",
    "result",
    "research",
    "season",
    "seat",
    "sealed",
    "api",
    "alpha",
    "about",
    "again",
    "answer",
    "asked",
    "always",
    "agents",
    "another",
    "any",
    "around",
    "attach",
    "author",
    "away",
    "back",
    "because",
    "between",
    "both",
    "bug",
    "cache",
    "change",
    "check",
    "client",
    "code",
    "column",
    "config",
    "cost",
    "daemon",
    "data",
    "database",
    "day",
    "default",
    "design",
    "diff",
    "done",
    "draft",
    "edit",
    "error",
    "event",
    "every",
    "feature",
    "field",
    "filter",
    "fix",
    "flag",
    "form",
    "found",
    "git",
    "given",
    "group",
    "held",
    "help",
    "history",
    "hour",
    "issue",
    "journal",
    "keep",
    "key",
    "kind",
    "label",
    "last",
    "later",
    "layout",
    "line",
    "link",
    "list",
    "load",
    "local",
    "log",
    "look",
    "main",
    "mark",
    "memory",
    "menu",
    "minute",
    "model",
    "module",
    "move",
    "name",
    "next",
    "note",
    "number",
    "open",
    "owner",
    "package",
    "panel",
    "part",
    "path",
    "person",
    "plan",
    "play",
    "port",
    "post",
    "prompt",
    "read",
    "ready",
    "remove",
    "report",
    "request",
    "route",
    "row",
    "rule",
    "run",
    "runner",
    "save",
    "schema",
    "screen",
    "script",
    "share",
    "shop",
    "show",
    "side",
    "sign",
    "slow",
    "small",
    "sort",
    "source",
    "start",
    "state",
    "status",
    "step",
    "store",
    "style",
    "tag",
    "task",
    "team",
    "text",
    "thread",
    "time",
    "title",
    "today",
    "token",
    "tool",
    "tree",
    "turn",
    "type",
    "update",
    "user",
    "value",
    "version",
    "view",
    "wait",
    "wall",
    "week",
    "window",
    "write",
    "year",
    "budget",
    "invoice",
    "customer",
    "order",
    "stock",
    "checkout",
    "cart",
    "price",
    "payment",
    "shipping",
    "account",
    "archive",
    "application",
];
/// Words of the set's queries that no filler is called by, though many say them.
const UNTITLED: &[&str] = &["search", "searched", "searching", "index", "research", "archive", "trigram"];
const NAMES: &[&str] = &[
    "Ada", "Bo", "Cyra", "Dov", "Esme", "Femi", "Gus", "Hana", "Ivo", "Jun", "Kit", "Lior", "Mae", "Nils",
    "Oona", "Pim", "Quin", "Rhea", "Teo", "Uma",
];
const LABELS: &[&str] = &["bug", "feature", "performance", "docs", "urgent"];
const STATUSES: &[&str] = &["backlog", "ready", "doing", "review", "done"];
/// Japanese for the filler of one channel: none of it says 検索.
const JAPANESE: &[&str] = &["設計", "会議", "予定", "確認", "変更", "資料", "顧客", "注文", "在庫", "報告"];

/// Numbers drawn from the seed (SplitMix64): the same every run, on every system.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// From 0 up to one.
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    /// Below `n`, the low ones far more often, as words are said.
    fn skewed(&mut self, n: usize) -> usize {
        let u = self.unit();
        ((u * u * u) * n as f64) as usize % n.max(1)
    }

    fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

/// Words nobody says, made of syllables that begin with none of `s`, `a`
/// or `c` and hold no `h`: never `sea`, `arch` or a word near `search`.
fn made_up(seeded: &mut Seeded, count: usize) -> Vec<String> {
    const STARTS: &[&str] =
        &["b", "d", "f", "g", "k", "l", "m", "n", "p", "r", "t", "v", "z", "br", "tr", "gl"];
    const VOWELS: &[&str] = &["a", "e", "i", "o", "u", "ai", "ou"];
    (0..count)
        .map(|_| {
            let syllables = 2 + seeded.below(2);
            (0..syllables).map(|_| format!("{}{}", seeded.pick(STARTS), seeded.pick(VOWELS))).collect()
        })
        .collect()
}

struct Writer {
    seeded: Seeded,
    made_up: Vec<String>,
}

impl Writer {
    fn word(&mut self) -> String {
        if self.seeded.chance(0.7) {
            COMMON[self.seeded.skewed(COMMON.len())].to_string()
        } else {
            let at = self.seeded.skewed(self.made_up.len());
            self.made_up[at].clone()
        }
    }

    /// Sentences of so many words in all.
    fn prose(&mut self, words: usize) -> String {
        let mut out = String::with_capacity(words * 7);
        let mut in_sentence = 0;
        for at in 0..words {
            let mut word = self.word();
            if in_sentence == 0
                && let Some(first) = word.get(..1)
            {
                word = format!("{}{}", first.to_uppercase(), &word[1..]);
            }
            out.push_str(&word);
            in_sentence += 1;
            if at + 1 == words || (in_sentence > 7 && self.seeded.chance(0.2)) {
                out.push_str(". ");
                in_sentence = 0;
            } else {
                out.push(' ');
            }
        }
        out.trim_end().to_string()
    }

    /// A title of `least` words and up to `more` again.
    fn title_of(&mut self, least: usize, more: usize) -> String {
        let words = least + self.seeded.below(more);
        self.title(words)
    }

    /// A title of so many words, none of those the set's queries are
    /// about ([`UNTITLED`]): what is called by them was planted.
    fn title(&mut self, words: usize) -> String {
        let mut said: Vec<String> = Vec::with_capacity(words);
        while said.len() < words {
            let word = self.word();
            if !UNTITLED.contains(&word.as_str()) {
                said.push(word);
            }
        }
        let title = said.join(" ");
        format!("{}{}", title[..1].to_uppercase(), &title[1..])
    }

    /// A Markdown document of about `bytes`, under headings.
    fn document(&mut self, title: &str, bytes: usize) -> String {
        let mut out = format!("# {title}\n\n{}\n", self.prose(20));
        while out.len() < bytes {
            out.push_str(&format!("\n## {}\n\n", self.title(3)));
            for _ in 0..1 + self.seeded.below(3) {
                let words = 30 + self.seeded.below(60);
                out.push_str(&format!("{}\n\n", self.prose(words)));
            }
        }
        out
    }

    /// Source code of about `bytes`.
    fn code(&mut self, bytes: usize) -> String {
        let mut out = String::with_capacity(bytes + 200);
        while out.len() < bytes {
            let (name, kind) = (self.word(), self.word());
            let words = 8 + self.seeded.below(10);
            out.push_str(&format!("/// {}\n", self.prose(words)));
            out.push_str(&format!(
                "pub fn {name}_{kind}(value: &str) -> Result<{}, Error> {{\n",
                self.word()
            ));
            for _ in 0..3 + self.seeded.below(8) {
                let line = match self.seeded.below(3) {
                    0 => format!(
                        "    let {} = {}.{}({});\n",
                        self.word(),
                        self.word(),
                        self.word(),
                        self.seeded.below(99)
                    ),
                    1 => {
                        let words = 6 + self.seeded.below(8);
                        format!("    // {}\n", self.prose(words))
                    }
                    _ => format!(
                        "    if {}.{}() {{ return Ok({}); }}\n",
                        self.word(),
                        self.word(),
                        self.word()
                    ),
                };
                out.push_str(&line);
            }
            out.push_str("}\n\n");
        }
        out
    }
}

/// The corpus: what is indexed, and what is found by its name.
pub struct Factory {
    pub entries: Vec<Entry>,
    pub named: Vec<Named>,
}

impl Factory {
    /// The bytes of what the entries say, titles and bodies.
    pub fn bytes(&self) -> usize {
        self.entries.iter().map(|entry| entry.title.len() + entry.body.len()).sum()
    }
}

fn base(reference: &str, kind: &str, project: Option<&str>, title: &str, body: String) -> Entry {
    Entry {
        reference: reference.into(),
        stamp: "1".into(),
        kind: kind.into(),
        project: project.map(str::to_string),
        title: title.into(),
        body,
        link: json!({ "id": reference }),
        ..Entry::default()
    }
}

fn file(project: &str, path: &str, body: String, updated: i64) -> Entry {
    let mut entry = base(&format!("file:{project}/{path}"), "file", Some(project), path, body);
    entry.link = json!({ "path": path });
    entry.fields = fields([("path", json!(path))]);
    entry.updated = updated;
    entry
}

/// A document as the factory keeps one: no time it changed (a library's file).
fn document(project: &str, path: &str, title: &str, body: String) -> Entry {
    let mut entry = base(&format!("file:{project}/{path}"), "document", Some(project), title, body);
    entry.link = json!({ "path": path, "library": "Docs", "where": "Docs" });
    entry.fields = fields([("path", json!(path)), ("library", json!("Docs"))]);
    entry
}

fn card(
    id: &str,
    project: &str,
    title: &str,
    status: &str,
    body: String,
    labels: &[&str],
    updated: i64,
) -> Entry {
    let mut entry = base(&format!("item:{id}"), "card", Some(project), &format!("{title} · {status}"), body);
    entry.link = json!({ "id": id });
    entry.labels = labels.iter().map(|label| label.to_string()).collect();
    entry.fields = fields([("status", json!(status)), ("id", json!(id))]);
    entry.updated = updated;
    entry
}

fn message(
    channel: &str,
    id: &str,
    project: Option<&str>,
    author: &str,
    body: String,
    updated: i64,
) -> Entry {
    let title = format!("#{channel} · {author}");
    let mut entry = base(&format!("msg:{channel}/{id}"), "message", project, &title, body);
    entry.link = json!({ "channel": channel, "id": id });
    entry.by = vec![format!("user:{}", author.to_lowercase()), author.to_lowercase()];
    entry.fields = fields([("channel", json!(channel))]);
    entry.updated = updated;
    entry
}

fn row(id: &str, kind: &str, project: &str, title: &str, body: String, updated: i64) -> Entry {
    let mut entry = base(&format!("row:{id}"), kind, Some(project), title, body);
    entry.link = json!({ "id": id, "table": if kind == "topic" { "topics" } else { "notes" } });
    entry.updated = updated;
    entry
}

fn fields<const N: usize>(pairs: [(&str, Value); N]) -> Map<String, Value> {
    pairs.into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}

/// The corpus as it stands at `now`.
pub fn factory(now: i64) -> Factory {
    let mut seeded = Seeded(SEED);
    let made_up = made_up(&mut seeded, 4_000);
    let mut writer = Writer { seeded, made_up };
    let mut entries = Vec::with_capacity(8_000);
    let ago = |writer: &mut Writer, most_days: usize| {
        now - writer.seeded.skewed(most_days * 24) as i64 * DAY / 24 - DAY / 2
    };

    for at in 0..FILES {
        let project = PROJECTS[at % PROJECTS.len()];
        // From 1 KB to 100 KB, as many of each size's tenfold as another's.
        let bytes = (1_000.0 * 100f64.powf(writer.seeded.unit())) as usize;
        let (folder, name) = (writer.made_up[at % 500].clone(), writer.word());
        let path = format!("src/{folder}/{name}_{at}.rs");
        let body = writer.code(bytes);
        let updated = ago(&mut writer, 200);
        entries.push(file(project, &path, body, updated));
    }
    for at in 0..DOCUMENTS {
        let project = PROJECTS[at % PROJECTS.len()];
        let bytes = (500.0 * 40f64.powf(writer.seeded.unit())) as usize;
        let title = writer.title_of(2, 4);
        let body = writer.document(&title, bytes);
        entries.push(document(project, &format!("docs/{at}.md"), &title, body));
    }
    for at in 0..TOPICS {
        let project = PROJECTS[at % PROJECTS.len()];
        let title = writer.title_of(3, 4);
        let words = 60 + writer.seeded.below(400);
        let body = writer.prose(words);
        let updated = ago(&mut writer, 120);
        entries.push(row(&format!("topic-{at}"), "topic", project, &title, body, updated));
    }
    for at in 0..REPLIES {
        let topic = writer.seeded.below(TOPICS);
        let project = PROJECTS[topic % PROJECTS.len()];
        let title = entries[FILES + DOCUMENTS + topic].title.clone();
        let words = 8 + writer.seeded.below(60);
        let body = writer.prose(words);
        let updated = ago(&mut writer, 120);
        let mut reply = row(&format!("topic-{topic}/r{}", at + 1), "topic", project, &title, body, updated);
        reply.link["reply"] = json!(at + 1);
        entries.push(reply);
    }
    for at in 0..CARDS {
        let project = PROJECTS[at % PROJECTS.len()];
        let number = 100 + at;
        let title = writer.title_of(3, 5);
        let status = writer.seeded.pick(STATUSES);
        let words = writer.seeded.below(150);
        let body = writer.prose(words);
        let labels: Vec<&str> = LABELS.iter().copied().filter(|_| writer.seeded.chance(0.15)).collect();
        let updated = ago(&mut writer, 120);
        entries.push(card(&format!("{project}-{number}"), project, &title, status, body, &labels, updated));
    }
    let channels: Vec<(String, Option<&str>)> = PROJECTS
        .iter()
        .map(|project| (project.to_string(), Some(*project)))
        .chain([
            ("general".to_string(), None),
            (PRIVATE.to_string(), None),
            ("shop-design".to_string(), Some("shop")),
        ])
        .collect();
    for at in 0..MESSAGES {
        let (channel, project) = &channels[writer.seeded.below(channels.len())];
        let author = writer.seeded.pick(NAMES);
        let body = if *project == Some("meadow") && writer.seeded.chance(0.2) {
            (0..3 + writer.seeded.below(6))
                .map(|_| writer.seeded.pick(JAPANESE))
                .collect::<Vec<_>>()
                .join("の")
        } else {
            let words = 4 + writer.seeded.below(40);
            writer.prose(words)
        };
        let updated = ago(&mut writer, 60);
        entries.push(message(channel, &format!("m{at}"), *project, author, body, updated));
    }
    for at in 0..RECORDS {
        let project = PROJECTS[at % PROJECTS.len()];
        let title = writer.title_of(2, 4);
        let words = 5 + writer.seeded.below(50);
        let body = writer.prose(words);
        let updated = ago(&mut writer, 300);
        let mut record = row(&format!("note-{at}"), "record", project, &title, body, updated);
        record.fields = fields([("status", json!(writer.seeded.pick(STATUSES)))]);
        entries.push(record);
    }
    for at in 0..URGENT_DECOYS {
        let project = PROJECTS[[0, 2, 3, 4][at % 4]];
        let words = 10 + writer.seeded.below(30);
        let body = format!("The search {} search: {}", writer.prose(6), writer.prose(words));
        let title = writer.title(4);
        let updated = now - (1 + writer.seeded.below(6)) as i64 * DAY;
        entries.push(card(
            &format!("{project}-{}", 3000 + at),
            project,
            &title,
            "ready",
            body,
            &["urgent"],
            updated,
        ));
    }
    entries.extend(planted(&mut writer, now));
    Factory { entries, named: named(&mut writer) }
}

/// The golden entries: what each query of the set is to find first.
fn planted(writer: &mut Writer, now: i64) -> Vec<Entry> {
    let lately = now - 2 * DAY;
    let filler = |writer: &mut Writer, words: usize| writer.prose(words);
    let mut planted = vec![
        document(
            "atlas",
            "docs/search.md",
            "Search architecture",
            format!(
                "# Search architecture\n\n{}\n\n## How a search is asked\n\nThe search box asks as each letter is typed. {}\n\n## Ranking\n\n{}\n",
                filler(writer, 40),
                filler(writer, 60),
                filler(writer, 60)
            ),
        ),
        document(
            "atlas",
            "docs/search-index.md",
            "The search index",
            format!(
                "# The search index\n\n{}\n\n## Keeping the search index\n\nThe search index keeps every word once. {}\n",
                filler(writer, 60),
                filler(writer, 120)
            ),
        ),
        document(
            "harbor",
            "docs/notes-kept.md",
            "Notes kept",
            format!(
                "# Notes kept\n\nWhat to search for is kept in an index by the day. {}\n",
                filler(writer, 40)
            ),
        ),
        document(
            "atlas",
            "docs/trigrams.md",
            "Search by trigram",
            format!("# Search by trigram\n\nEvery trigram of the search is kept. {}\n", filler(writer, 200)),
        ),
        document(
            "meadow",
            "docs/sea.md",
            "Sea level readings",
            format!("# Sea level readings\n\nThe sea rose by a little. {}\n", filler(writer, 40)),
        ),
        document(
            "harbor",
            "docs/research.md",
            "Research budget",
            format!("# Research budget\n\nWhat research costs. {}\n", filler(writer, 40)),
        ),
        card(
            "quarry-1777",
            "quarry",
            "rareidentifier99 is said at every start",
            "doing",
            filler(writer, 30),
            &["bug"],
            lately,
        ),
        file(
            "quarry",
            "src/boot/started.rs",
            format!("{}\n    log(\"rareidentifier99\");\n{}", writer.code(4_000), writer.code(4_000)),
            lately,
        ),
        document(
            "shop",
            "docs/architecture.md",
            "Architecture of the shop",
            format!("# Architecture of the shop\n\n{}\n", filler(writer, 80)),
        ),
        document(
            "atlas",
            "docs/typos.md",
            "Words typed wrong",
            format!(
                "# Words typed wrong\n\nThe index's words are read through fts5vocab. {}\n\n## Nearest\n\nfts5vocab gives each word with its count. {}\n",
                filler(writer, 30),
                filler(writer, 30)
            ),
        ),
        document(
            "meadow",
            "docs/kensaku.md",
            "検索エンジンの設計",
            "# 検索エンジンの設計\n\n全文検索の索引は語ごとに持つ。検索は文字の三つ組でも引く。\n"
                .to_string(),
        ),
        message("meadow", "m-kensaku", Some("meadow"), "Jun", "全文検索が遅い".to_string(), lately),
        row(
            "topic-search",
            "topic",
            "atlas",
            "Search feels sluggish",
            format!("The search box waits before it asks. {}", filler(writer, 80)),
            lately,
        ),
        file(
            "atlas",
            "crates/search/src/finding.rs",
            // What a search module says: the word at every function.
            format!(
                "//! Finding: the search asked a page at a time.\n{}",
                writer.code(60_000).replace("/// ", "/// The search: ")
            ),
            lately,
        ),
        card(
            "atlas-12",
            "atlas",
            "Search is slow on short prefixes",
            "doing",
            format!("Two letters take a second to search. {}", filler(writer, 40)),
            &["performance"],
            lately,
        ),
        message(
            "general",
            "m-search",
            None,
            "Ada",
            "search: the search box feels sluggish when I type two letters into search".to_string(),
            lately,
        ),
        message(
            PRIVATE,
            "m-search",
            None,
            "Bo",
            "search search: what the search costs us next quarter".to_string(),
            lately,
        ),
        // Says `search` once in much else: far down by its words alone,
        // and of the project being looked at (Q18).
        card(
            "atlas-40",
            "atlas",
            "Quarterly numbers for the owner",
            "ready",
            format!("{} The search went into it. {}", filler(writer, 120), filler(writer, 120)),
            &["urgent"],
            now - 3 * DAY,
        ),
    ];
    // What was said on the golden topic, one reply of it saying `search`.
    for seq in 1..=6 {
        let body = if seq == 5 {
            "I timed the search: two letters took a second.".to_string()
        } else {
            filler(writer, 20)
        };
        let mut reply =
            row(&format!("topic-search/r{seq}"), "topic", "atlas", "Search feels sluggish", body, lately);
        reply.link["reply"] = json!(seq);
        planted.push(reply);
    }
    planted
}

/// Projects, channels, people, agents and runs, each by what it is called.
fn named(writer: &mut Writer) -> Vec<Named> {
    let mut named = Vec::new();
    let one =
        |reference: String, kind: &'static str, project: Option<&str>, title: String, also: Vec<String>| {
            Named {
                reference,
                kind,
                project: project.map(str::to_string),
                title,
                also,
                place: None,
                link: json!({}),
            }
        };
    for project in PROJECTS {
        let title = format!("{}{}", project[..1].to_uppercase(), &project[1..]);
        named.push(one(
            format!("project:{project}"),
            "project",
            Some(project),
            title,
            vec![project.to_string()],
        ));
        named.push(one(
            format!("channel:{project}"),
            "channel",
            Some(project),
            format!("#{project}"),
            vec![],
        ));
        for role in ["architect", "worker"] {
            let name = format!("{project}-{role}");
            named.push(one(format!("agent:{name}"), "agent", None, name.clone(), vec![format!("@{name}")]));
        }
    }
    for channel in ["general", PRIVATE, "shop-design"] {
        named.push(one(format!("channel:{channel}"), "channel", None, format!("#{channel}"), vec![]));
    }
    for person in NAMES {
        let handle = person.to_lowercase();
        named.push(one(
            format!("user:{handle}"),
            "person",
            None,
            person.to_string(),
            vec![format!("@{handle}")],
        ));
    }
    for at in 0..200 {
        let project = PROJECTS[at % PROJECTS.len()];
        let id = format!("run_{:08x}", writer.seeded.next() as u32);
        let title = format!("std/card on {project}-{}", 100 + at);
        named.push(one(format!("run:{id}"), "run", Some(project), title, vec![id]));
    }
    named
}
