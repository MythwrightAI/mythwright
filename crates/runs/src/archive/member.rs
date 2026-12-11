//! A part as it is written and read: lines, a run each, in gzip members of
//! about [`MEMBER_BYTES`] of lines each, one after another, which is a gzip
//! file as any reader of one reads it.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use flate2::Compression;
use flate2::read::{GzDecoder, MultiGzDecoder};
use flate2::write::GzEncoder;

use super::{MEMBER_BYTES, PART_BYTES, PART_RUNS};

/// A part being written: the members finished, and the lines of the one
/// not yet finished.
#[derive(Default)]
pub(crate) struct Writer {
    bytes: Vec<u8>,
    lines: Vec<u8>,
    runs: Vec<String>,
    /// Each run written, with the member it is in.
    pub(crate) placed: Placed,
}

/// Each run of a part, with where its member begins and how long it is.
pub(crate) type Placed = Vec<(String, u64, u64)>;

impl Writer {
    /// Adds a run's line, finishing its member once it holds enough.
    pub(crate) fn add(&mut self, run: &str, line: &str) -> std::io::Result<()> {
        self.lines.extend_from_slice(line.as_bytes());
        self.lines.push(b'\n');
        self.runs.push(run.to_string());
        if self.lines.len() >= MEMBER_BYTES {
            self.member()?;
        }
        Ok(())
    }

    fn member(&mut self) -> std::io::Result<()> {
        if self.runs.is_empty() {
            return Ok(());
        }
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&self.lines)?;
        let member = encoder.finish()?;
        let (offset, length) = (self.bytes.len() as u64, member.len() as u64);
        self.bytes.extend_from_slice(&member);
        self.placed.extend(self.runs.drain(..).map(|run| (run, offset, length)));
        self.lines.clear();
        Ok(())
    }

    /// Whether the part is as large as a part may be: no member more
    /// is begun once one more could take it past [`PART_BYTES`], and no
    /// run more is added past [`PART_RUNS`].
    pub(crate) fn full(&self) -> bool {
        self.bytes.len() + MEMBER_BYTES / 2 >= PART_BYTES || self.placed.len() + self.runs.len() >= PART_RUNS
    }

    /// The part whole, and where each of its runs is.
    pub(crate) fn finish(mut self) -> std::io::Result<(Vec<u8>, Placed)> {
        self.member()?;
        Ok((self.bytes, self.placed))
    }
}

/// The lines of one member of a part.
pub(crate) fn member(file: &Path, offset: u64, length: u64) -> std::io::Result<String> {
    let mut opened = std::fs::File::open(file)?;
    opened.seek(SeekFrom::Start(offset))?;
    let mut packed = vec![0; usize::try_from(length).unwrap_or(usize::MAX).min(64 << 20)];
    opened.read_exact(&mut packed)?;
    let mut lines = String::new();
    GzDecoder::new(packed.as_slice()).read_to_string(&mut lines)?;
    Ok(lines)
}

/// Every line of a part, as `zcat` reads it.
pub(crate) fn whole(file: &Path) -> std::io::Result<String> {
    let mut lines = String::new();
    MultiGzDecoder::new(std::fs::File::open(file)?).read_to_string(&mut lines)?;
    Ok(lines)
}
