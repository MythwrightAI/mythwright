//! Lines of values parted by a separator, as RFC 4180 writes them: a value
//! in double quotes may hold the separator, a line's end and a quote
//! written twice; a line ends at `\n` or `\r\n`. Written here, a page of
//! plain code, rather than brought in: what is read of it is small and
//! fixed, and its cases are in the suite (`read.rs`).

/// The records of `text` parted by `sep`, at most `most` of them (and
/// whether there were more): each its values, as written, quotes taken
/// off. An empty line is no record. A quote opened and never closed is
/// refused, with the line it was opened on.
pub fn records(text: &str, sep: char, most: usize) -> Result<(Vec<Vec<String>>, bool), String> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut value = String::new();
    let mut quoted = false;
    // Whether the value began with a quote: what comes after its closing quote is kept as written.
    let mut began_quoted = false;
    let mut line = 1usize;
    let mut opened_on = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    value.push('"');
                }
                '"' => quoted = false,
                '\n' => {
                    line += 1;
                    value.push('\n');
                }
                other => value.push(other),
            }
            continue;
        }
        match c {
            '"' if value.is_empty() && !began_quoted => {
                quoted = true;
                began_quoted = true;
                opened_on = line;
            }
            c if c == sep => {
                record.push(std::mem::take(&mut value));
                began_quoted = false;
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                line += 1;
                ended(&mut record, &mut value, &mut out);
                began_quoted = false;
                if out.len() > most {
                    out.truncate(most);
                    return Ok((out, true));
                }
            }
            other => value.push(other),
        }
    }
    if quoted {
        return Err(format!("a value is opened with a quote on line {opened_on} and never closed"));
    }
    if !value.is_empty() || !record.is_empty() {
        ended(&mut record, &mut value, &mut out);
    }
    let more = out.len() > most;
    out.truncate(most);
    Ok((out, more))
}

/// Ends the record a line held: a line with nothing on it is no record.
fn ended(record: &mut Vec<String>, value: &mut String, out: &mut Vec<Vec<String>>) {
    record.push(std::mem::take(value));
    let whole = std::mem::take(record);
    if !(whole.len() == 1 && whole[0].is_empty()) {
        out.push(whole);
    }
}

/// What most likely parts the lines of `text`: of a comma, a semicolon,
/// a tab and a bar, the one that parts the first lines into the same
/// number of values, more than one, most often; a comma where none does.
pub fn separator(text: &str) -> char {
    let head: String = text.chars().take(64 * 1024).collect();
    let mut best = (',', 0usize, 0usize);
    for sep in [',', ';', '\t', '|'] {
        let Ok((lines, _)) = records(&head, sep, 20) else { continue };
        // The commonest count of values a line, and how many lines have it.
        let mut counts: Vec<(usize, usize)> = Vec::new();
        for one in lines.iter().map(Vec::len) {
            match counts.iter_mut().find(|(count, _)| *count == one) {
                Some((_, n)) => *n += 1,
                None => counts.push((one, 1)),
            }
        }
        let Some(&(width, lines)) = counts.iter().max_by_key(|(width, n)| (*n, *width)) else { continue };
        if width > 1 && (lines, width) > (best.1, best.2) {
            best = (sep, lines, width);
        }
    }
    best.0
}
