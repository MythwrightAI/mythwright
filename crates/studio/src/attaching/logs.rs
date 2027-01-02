//! Text attachments. Index once, then seek to the nearest line boundary before each window.
use super::{Log, Mark, Records, Say};
use kernel::{Error, Principal, Result};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Seek, SeekFrom};

#[derive(Default)]
pub struct Notes {
    pub says: String,
    pub marks: Vec<String>,
}

fn range(lines: usize, spec: &str) -> Result<(usize, usize)> {
    let (a, b) = spec.split_once('-').unwrap_or((spec, spec));
    match (a.parse::<usize>(), b.parse::<usize>()) {
        (Ok(first), Ok(last)) if first > 0 && first <= last && last <= lines => Ok((first, last)),
        _ => Err(Error::invalid(format!(
            "This file has {lines} lines, so choose a line or range within 1–{lines} instead of `{spec}`."
        ))),
    }
}

fn short(words: &str) -> Result<String> {
    if words.trim().is_empty() || words.contains(['\r', '\n']) || words.chars().count() > 400 {
        return Err(Error::invalid("Give one line of up to 400 characters."));
    }
    Ok(words.trim().into())
}

fn change(log: &mut Log, spec: &str, why: Option<&str>) -> Result<Mark> {
    let (first, last) = range(log.lines, spec)?;
    let found = log.marks.iter().position(|m| (m.first, m.last) == (first, last));
    let Some(why) = why else {
        return found
            .map(|i| log.marks.remove(i))
            .ok_or_else(|| Error::invalid(format!("There is no mark on {spec} to remove.")));
    };
    if found.is_some() {
        return Err(Error::invalid(format!("Remove the mark on {spec} before marking it again.")));
    }
    let mark = Mark { first, last, why: short(why)? };
    log.marks.push(mark.clone());
    log.marks.sort_by_key(|m| (m.first, m.last));
    Ok(mark)
}

impl Notes {
    pub(super) fn index(self, bytes: &[u8]) -> Result<Option<Log>> {
        let Some(text) = std::str::from_utf8(bytes).ok().filter(|s| !s.contains('\0')) else {
            if self.marks.is_empty() && self.says.is_empty() {
                return Ok(None);
            }
            return Err(text_only());
        };
        let mut log = Log::default();
        if !self.says.is_empty() {
            log.says = short(&self.says)?;
        }
        let mut offset = 0;
        let mut next = 0;
        for line in text.split_inclusive('\n') {
            log.lines += 1;
            if offset >= next || line.len() > 16384 || log.lines.is_multiple_of(256) {
                log.checkpoints.push((log.lines, offset));
                next = offset + 16384;
            }
            offset += line.len() as u64;
        }
        for mark in self.marks {
            let (spec, why) = mark
                .split_once('=')
                .ok_or_else(|| Error::invalid("Give each mark as line=reason or first-last=reason."))?;
            change(&mut log, spec, Some(why))?;
        }
        Ok(Some(log))
    }
}

fn text_only() -> Error {
    Error::invalid("Only UTF-8 text attachments have lines to mark or comment on.")
}

pub(super) fn announce(
    writing: &mut journal::Writing<'_>,
    say: &Say,
    mark: &Mark,
    remove: bool,
) -> rusqlite::Result<()> {
    let mut data = say.data.clone();
    data["lines"] = json!(if mark.first == mark.last {
        mark.first.to_string()
    } else {
        format!("{}-{}", mark.first, mark.last)
    });
    data["action"] = json!(if remove { "unmarked" } else { "marked" });
    data["why"] = json!(mark.why);
    if remove {
        writing.say("record.unmarked", say.source.clone(), data)?;
    } else {
        writing.say("record.marked", say.source.clone(), data)?;
    }
    Ok(())
}

fn read(file: &mut BufReader<std::fs::File>, log: &Log, first: usize, last: usize) -> Result<Vec<Value>> {
    let at = log.checkpoints.partition_point(|(line, _)| *line <= first);
    let (start, offset) = log.checkpoints[..at].last().copied().unwrap_or((1, 0));
    file.seek(SeekFrom::Start(offset))?;
    for _ in start..first {
        file.skip_until(b'\n')?;
    }
    let mut lines = Vec::new();
    for number in first..=last {
        let mut line = String::new();
        if file.read_line(&mut line)? == 0 {
            return Err(Error::internal("The attached file ended before the requested line."));
        }
        lines.push(json!({"number":number,"text":line.trim_end_matches(['\r','\n'])}));
    }
    Ok(lines)
}

impl Records {
    pub async fn mark(&self, id: &str, spec: &str, why: Option<&str>, by: &Principal) -> Result<Mark> {
        let (attached, path) = self.attachment(id, by).await?;
        let _turn = self.collections.changing(&attached.record).await;
        let (collection, record) = self.collections.record(&attached.record).await?;
        let actor = by.key.as_ref().map_or_else(|| by.actor(), |k| format!("key:{k}"));
        if actor != attached.by {
            collection.may_change(by)?;
        }
        typed::models::not_held(&collection, &record.id, &record.data)?;
        let (mut row, _) = self.attachment(id, by).await?;
        let say = Self::said((&collection, &record), &row, by, None).carrying(&collection, &record.data);
        // An attachment from before the index was introduced is indexed on its first mark.
        if row.log.is_none() {
            row.log = Notes::default().index(&std::fs::read(path)?)?;
        }
        let log = row.log.as_mut().ok_or_else(text_only)?;
        let mark = change(log, spec, why)?;
        let (stored, changed, remove) = (json!(log).to_string(), mark.clone(), why.is_none());
        self.collections
            .rows(&collection.project)
            .write(move |writing| {
                writing.transaction().execute(
                    "UPDATE record_attachments SET log=?1 WHERE id=?2",
                    rusqlite::params![stored, row.id],
                )?;
                announce(writing, &say, &changed, remove)
            })
            .await?;
        Ok(mark)
    }

    pub async fn log_view(&self, id: &str, window: Option<&str>, by: &Principal) -> Result<Value> {
        let (row, path) = self.attachment(id, by).await?;
        let log = row.log.as_ref().ok_or_else(text_only)?;
        let mut file = BufReader::new(std::fs::File::open(path)?);
        if let Some(spec) = window {
            let (first, last) = range(log.lines, spec)?;
            return Ok(json!({"lines":read(&mut file,log,first,last)?}));
        }
        let mut lines = Vec::new();
        let mut folds = Vec::new();
        let mut next = 1;
        for m in &log.marks {
            if next < m.first {
                folds.push(json!({"first":next,"count":m.first-next}));
            }
            if m.last >= next {
                lines.extend(read(&mut file, log, next.max(m.first), m.last)?);
                next = m.last + 1;
            }
        }
        if next <= log.lines {
            folds.push(json!({"first":next,"count":log.lines+1-next}));
        }
        let history = self.collections.history(&row.record).await?;
        let mut threads = std::collections::HashMap::new();
        let mut comments = Vec::new();
        for line in history.into_iter().filter(|l| l.topic == crate::records::COMMENTED) {
            let number = target(&line.data)
                .filter(|(attachment, _)| attachment == id)
                .map(|(_, n)| n)
                .or_else(|| threads.get(&line.data["parent"].as_u64()?).copied());
            if let Some(n) = number {
                threads.insert(line.seq, n);
                comments.push(json!({"number":n,"comment":line}));
            }
        }
        Ok(
            json!({"says":log.says,"total":log.lines,"marks":log.marks,"lines":lines,"folds":folds,"comments":comments}),
        )
    }
}

pub(crate) fn target(data: &Value) -> Option<(String, usize)> {
    let (key, n) = data["anchor"]["part"].as_str()?.strip_prefix("log:")?.split_once(':')?;
    Some((format!("ratt_{key}"), n.parse().ok()?))
}

impl Records {
    /// An anchor has a stable identity even on a blank line or one repeated many times.
    pub async fn line_anchor(
        &self,
        record: &str,
        line: &str,
        by: &Principal,
    ) -> Result<kernel::anchor::Anchor> {
        let (id, spec) =
            line.split_once(':').ok_or_else(|| Error::invalid("Give a line as attachment:line."))?;
        let (row, path) = self.attachment(id, by).await?;
        if row.record != record {
            return Err(Error::invalid("Choose an attachment of this record."));
        }
        let log = row.log.as_ref().ok_or_else(text_only)?;
        let n = spec.parse::<usize>().map_err(|_| Error::invalid("Choose one line by number."))?;
        range(log.lines, spec)?;
        let mut file = BufReader::new(std::fs::File::open(path)?);
        let lines = read(&mut file, log, n, n)?;
        let text = lines[0]["text"].as_str().unwrap_or_default().trim();
        let quote = if text.is_empty() {
            format!("Line {n}")
        } else {
            text.chars().take(kernel::anchor::MOST_QUOTED).collect()
        };
        Ok(kernel::anchor::Anchor {
            quote,
            part: format!("log:{}:{n}", id.trim_start_matches("ratt_")),
            before: String::new(),
            after: String::new(),
            under: Vec::new(),
        })
    }

    pub async fn log_context(&self, record: &str, data: &Value, by: &Principal) -> Option<String> {
        let (id, n) = target(data)?;
        let (row, path) = self.attachment(&id, by).await.ok()?;
        if row.record != record {
            return None;
        }
        let log = row.log?;
        if n == 0 || n > log.lines {
            return None;
        }
        let mut file = BufReader::new(std::fs::File::open(path).ok()?);
        let lines = read(&mut file, &log, n.saturating_sub(1).max(1), (n + 1).min(log.lines)).ok()?;
        let mut shown = format!("{} ({id}), line {n}", row.name);
        for line in lines {
            let words: String = line["text"].as_str()?.chars().take(2000).collect();
            shown.push_str(&format!("\n{}  {words}", line["number"]));
        }
        Some(shown)
    }
}
