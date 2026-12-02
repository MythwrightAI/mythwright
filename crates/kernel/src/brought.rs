//! A file brought into a project's folder from somewhere else: pasted
//! into a document, dropped on a folder. What it is called there, what
//! kind of thing it is, and how a page shows it. Plain functions of a name
//! and its bytes, so that the rules are one table of cases each.
//!
//! **What it is called** is the name it came with, made safe to keep on
//! any system and to write in a Markdown address unescaped: the last part
//! of a path only; no letter a system refuses in a name (`<>:"/\|?*`,
//! control characters) nor one that would end or change a Markdown
//! address (`()[]{}#%`); spaces and those letters as `-`; no dot, dash or
//! space at either end (so nothing is hidden by its name); no name a
//! Windows device has (`CON`, `NUL`, `COM1`…); at most [`MOST_LETTERS`]
//! letters before the ending, which is written small. A name with no
//! ending is given the one its kind has, where the kind is known. Where
//! that name is taken in the folder, the next number is put before the
//! ending ([`numbered`]: `sketch-2.png`), and so on until one is free.
//!
//! **What kind it is** is what its name says ([`media_of`]), as everywhere
//! a project's file is handed out: nothing sent beside it is believed.
//!
//! **How it is shown** ([`shown`]): a picture a browser draws without
//! running anything (PNG, JPEG, GIF, WebP, AVIF, and an SVG that holds no
//! script, [`holds_script`]), a video or a sound the browser plays, a PDF
//! the browser's own viewer opens, and anything else as a file, by its name.

/// The most letters a name keeps before its ending.
pub const MOST_LETTERS: usize = 100;

/// What a name is called where nothing of it is left: by its kind.
const UNNAMED_PICTURE: &str = "picture";
const UNNAMED: &str = "file";

/// Letters a name is not kept with: those a system refuses in a name, and
/// those that would end or change a Markdown address (`()[]`, `#`, `%`).
const REFUSED: &str = "<>:\"|?*()[]{}#%";

/// Names a Windows device has, which no file there may be called, with
/// any ending.
const DEVICES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9",
    "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// What kind of thing a file is, as a media type, by the end of its name.
pub fn media_of(name: &str) -> &'static str {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).unwrap_or_default();
    match ending.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "ogv" => "video/ogg",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        _ => "application/octet-stream",
    }
}

/// The ending a file of a kind is given where its name has none.
pub fn ending_of(media: &str) -> Option<&'static str> {
    let media = media.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    Some(match media.as_str() {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/avif" => "avif",
        "image/svg+xml" => "svg",
        "application/pdf" => "pdf",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "audio/mpeg" => "mp3",
        "audio/ogg" => "ogg",
        "audio/wav" | "audio/x-wav" => "wav",
        "text/plain" => "txt",
        "text/markdown" => "md",
        "text/csv" => "csv",
        "application/json" => "json",
        "application/zip" => "zip",
        _ => return None,
    })
}

/// How a page shows a file brought in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Drawn as it is: in a document, `![](...)`.
    Picture,
    Video,
    Sound,
    /// Opened in the browser's own viewer.
    Pdf,
    /// Anything else, by its name, to be saved.
    File,
}

impl Shown {
    pub fn word(self) -> &'static str {
        match self {
            Shown::Picture => "picture",
            Shown::Video => "video",
            Shown::Sound => "sound",
            Shown::Pdf => "pdf",
            Shown::File => "file",
        }
    }
}

/// How a file called `name`, holding `bytes`, is shown.
pub fn shown(name: &str, bytes: &[u8]) -> Shown {
    match media_of(name) {
        "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/avif" => Shown::Picture,
        "image/svg+xml" if !holds_script(bytes) => Shown::Picture,
        "video/mp4" | "video/webm" | "video/ogg" => Shown::Video,
        "audio/mpeg" | "audio/mp4" | "audio/ogg" | "audio/wav" | "audio/flac" => Shown::Sound,
        "application/pdf" => Shown::Pdf,
        _ => Shown::File,
    }
}

/// Whether a drawing (an SVG) holds script, which would run where it is
/// opened by itself: a `<script>`, a `javascript:` address, or a word
/// `on…=` that would be an attribute run on an event. Read as words, so
/// that it errs on the side of saying so.
pub fn holds_script(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes).to_ascii_lowercase();
    let on = text.split(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '<' || c == '/').any(
        |word| {
            word.strip_prefix("on")
                .and_then(|rest| rest.split_once('='))
                .is_some_and(|(name, _)| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic()))
        },
    );
    on || text.contains("<script") || text.contains("javascript:")
}

/// A name a file came with, made safe to keep (see the module's words),
/// given an ending by its kind (`media`, as the request said) where it has
/// none.
pub fn safe_name(name: &str, media: Option<&str>) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let mut kept = String::new();
    for c in last.chars() {
        let refused = c.is_control() || c.is_whitespace() || REFUSED.contains(c);
        let c = if refused { '-' } else { c };
        // One dash for a run of what was refused.
        if c == '-' && kept.ends_with('-') {
            continue;
        }
        kept.push(c);
    }
    let trimmed = |text: &str| text.trim_matches(|c: char| c == '.' || c == '-' || c == ' ').to_string();
    let kept = trimmed(&kept);
    let (stem, ending) = match kept.rsplit_once('.') {
        Some((stem, ending))
            if !stem.is_empty()
                && (1..=10).contains(&ending.len())
                && ending.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            (trimmed(stem), Some(ending.to_ascii_lowercase()))
        }
        _ => (kept.clone(), None),
    };
    let ending = ending.or_else(|| media.and_then(ending_of).map(str::to_string));
    let mut stem: String = stem.chars().take(MOST_LETTERS).collect();
    stem = trimmed(&stem);
    if stem.is_empty() {
        let picture = media.is_some_and(|media| media.trim().to_ascii_lowercase().starts_with("image/"))
            || ending.as_deref().is_some_and(|ending| media_of(&format!("x.{ending}")).starts_with("image/"));
        stem = (if picture { UNNAMED_PICTURE } else { UNNAMED }).to_string();
    }
    let device = stem.split('.').next().unwrap_or_default().to_ascii_lowercase();
    if DEVICES.contains(&device.as_str()) {
        stem.push_str("-file");
    }
    match ending {
        Some(ending) => format!("{stem}.{ending}"),
        None => stem,
    }
}

/// The name a file is given where `name` is taken: the `n`th, with the
/// number before its ending. The first is the name itself.
pub fn numbered(name: &str, n: usize) -> String {
    if n <= 1 {
        return name.to_string();
    }
    match name.rsplit_once('.') {
        Some((stem, ending)) if !stem.is_empty() => format!("{stem}-{n}.{ending}"),
        _ => format!("{name}-{n}"),
    }
}

/// The part of a file asked for by a request's `Range` (`bytes=a-b`,
/// `bytes=a-`, `bytes=-n`), as the first byte and the last, of a file of
/// `size` bytes. `None` where nothing is asked for that can be answered
/// in one part: the whole file is then handed over.
pub fn range_of(said: &str, size: u64) -> Option<(u64, u64)> {
    let asked = said.trim().strip_prefix("bytes=")?;
    if asked.contains(',') || size == 0 {
        return None;
    }
    let (from, to) = asked.split_once('-')?;
    let (from, to) = (from.trim(), to.trim());
    let last = size - 1;
    match (from.is_empty(), to.is_empty()) {
        (true, true) => None,
        // The last `n` bytes.
        (true, false) => {
            let n: u64 = to.parse().ok()?;
            (n > 0).then(|| (size.saturating_sub(n), last))
        }
        (false, _) => {
            let from: u64 = from.parse().ok()?;
            let to: u64 = if to.is_empty() { last } else { to.parse().ok()? };
            (from <= to && from <= last).then(|| (from, to.min(last)))
        }
    }
}
