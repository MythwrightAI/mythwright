//! What of a message its writer says to whoever reads it, and what they
//! only show: a block of code, a span of code and a quotation are shown,
//! so a name in one of them (`@conductor`, written for somebody to copy)
//! speaks to nobody. The one rule of it, read as the client draws a
//! message (the classic client's `src/prose.ts`, the classic client's `src/codeblocks.ts`):
//!
//! - **A block of code**: from three backticks or more to as many again,
//!   anywhere on a line, or to the end where they are never closed; or,
//!   after an empty line or at the start, lines four further in than the
//!   words of the list item they are in (or than the margin), and the
//!   empty lines between them.
//! - **A quotation**: a line that begins with `>`.
//! - **A span of code**: a backtick to the next on the same line, with
//!   something that is no backtick between.
//!
//! Every case is a row of the kernel suite's `spoken.rs`.

/// `body` with what it shows and does not say made spaces, a letter for
/// each of its bytes, so that where anything said stands in `body` it
/// stands in what this gives, and lines stay where they were.
pub fn spoken(body: &str) -> String {
    let mut bytes = body.as_bytes().to_vec();
    blocks(&mut bytes);
    let mut lines = Vec::new();
    let mut start = 0;
    while start <= bytes.len() {
        let end = bytes[start..].iter().position(|byte| *byte == b'\n').map_or(bytes.len(), |at| start + at);
        lines.push(start..end);
        start = end + 1;
    }
    let code = indented(&lines.iter().map(|line| &bytes[line.clone()]).collect::<Vec<_>>());
    for (line, code) in lines.into_iter().zip(code) {
        match code || bytes.get(line.start) == Some(&b'>') {
            true => blank(&mut bytes[line]),
            false => spans(&mut bytes[line]),
        }
    }
    // Only whole letters were made spaces, each of its bytes one, so what is left is as whole as it was.
    String::from_utf8(bytes).unwrap_or_default()
}

/// Which lines are of a block of code by being written four further in than
/// the words of the list item they are in, or than the margin, after an
/// empty line: `indented` in the classic client's `src/codeblocks.ts`, line for line.
fn indented(lines: &[&[u8]]) -> Vec<bool> {
    let empty = |line: &[u8]| line.iter().all(u8::is_ascii_whitespace);
    let mut code = vec![false; lines.len()];
    // Where the words of each item of a list still open begin, the outermost first.
    let mut items: Vec<usize> = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        let after_empty = at == 0 || empty(lines[at - 1]);
        if let Some(words) = item(line) {
            items.retain(|begin| *begin <= in_by(line));
            items.push(words);
            at += 1;
            continue;
        }
        if after_empty && !empty(line) {
            items.retain(|begin| *begin <= in_by(line));
        }
        let far = items.last().copied().unwrap_or(0) + 4;
        if !(after_empty && !empty(line) && in_by(line) >= far) {
            at += 1;
            continue;
        }
        // It goes on through lines that far in and empty lines, and ends at its last line that far in.
        let goes = lines[at..].iter().take_while(|next| empty(next) || in_by(next) >= far).count();
        let end = (at..at + goes).rev().find(|next| !empty(lines[*next])).unwrap_or(at);
        code[at..=end].iter_mut().for_each(|one| *one = true);
        at = end + 1;
    }
    code
}

/// How far in a line is written, a tab going on to the next four.
fn in_by(line: &[u8]) -> usize {
    let mut column = 0;
    for byte in line {
        match byte {
            b' ' => column += 1,
            b'\t' => column += 4 - column % 4,
            _ => break,
        }
    }
    column
}

/// Where a list item's words begin, where the line is one: past how far in
/// it is (spaces only), its mark (`-`, `*`, `•` or a number of up to nine
/// digits and `.` or `)`), and the spaces after it, one where there are
/// more than four.
fn item(line: &[u8]) -> Option<usize> {
    let text = std::str::from_utf8(line).ok()?;
    let rest = text.trim_start_matches(' ');
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    // The mark's bytes, and how many letters wide it is.
    let (bytes, wide) = match rest.chars().next()? {
        letter @ ('-' | '*' | '•') => (letter.len_utf8(), 1),
        _ if (1..=9).contains(&digits) && matches!(rest.as_bytes().get(digits), Some(b'.' | b')')) => {
            (digits + 1, digits + 1)
        }
        _ => return None,
    };
    let after = &rest[bytes..];
    let spaces = after.bytes().take_while(|byte| *byte == b' ').count();
    let words = after[spaces..].chars().next().is_some_and(|letter| !letter.is_whitespace());
    (spaces > 0 && words).then(|| text.len() - rest.len() + wide + if spaces > 4 { 1 } else { spaces })
}

/// Blocks between runs of three backticks or more made spaces, their marks with them.
fn blocks(bytes: &mut [u8]) {
    let mut at = 0;
    while let Some((open, long)) = run(bytes, at, 3) {
        let close = run(bytes, open + long, long).map_or(bytes.len(), |(close, length)| close + length);
        blank(&mut bytes[open..close]);
        at = close;
    }
}

/// The first run of backticks at `from` or after it at least `least` long: where it begins, and how long it is.
fn run(bytes: &[u8], from: usize, least: usize) -> Option<(usize, usize)> {
    let mut at = from;
    while at < bytes.len() {
        let long = bytes[at..].iter().take_while(|byte| **byte == b'`').count();
        if long >= least {
            return Some((at, long));
        }
        at += long.max(1);
    }
    None
}

/// The spans of code on one line made spaces, their backticks with them.
fn spans(line: &mut [u8]) {
    let mut at = 0;
    while at < line.len() {
        let opens = line[at] == b'`' && line.get(at + 1).is_some_and(|next| *next != b'`');
        let close = line[at + 1..].iter().position(|byte| *byte == b'`').map(|to| at + 1 + to);
        match close.filter(|_| opens) {
            Some(close) => {
                blank(&mut line[at..=close]);
                at = close + 1;
            }
            None => at += 1,
        }
    }
}

/// Spaces in the place of every byte but a line's end.
fn blank(bytes: &mut [u8]) {
    for byte in bytes.iter_mut().filter(|byte| **byte != b'\n') {
        *byte = b' ';
    }
}

/// Names mentioned as `@name` in `body`, lowercase, in order, without repeats.
pub fn mentions(body: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find('@') {
        let before = rest[..at].chars().next_back();
        let name: String = rest[at + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        // `user@example.com` is not a mention.
        if !name.is_empty() && !before.is_some_and(|c| c.is_alphanumeric()) {
            let name = name.to_lowercase();
            if !found.contains(&name) {
                found.push(name);
            }
        }
        rest = &rest[at + 1..];
    }
    found
}
