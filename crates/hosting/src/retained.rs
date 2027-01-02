//! A command's wrapper owns its output even while the daemon is away.
//! Only the wrapper moves bytes. The reader uses absolute positions so
//! moving a prefix out never makes old lines look new after a restart.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub fn skipped(path: &Path) -> PathBuf {
    path.with_added_extension("skip")
}

pub fn base(path: &Path) -> io::Result<u64> {
    match fs::read_to_string(skipped(path)) {
        Ok(text) => text.parse().map_err(io::Error::other),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(error),
    }
}

pub struct Output {
    file: File,
    path: PathBuf,
    limit: u64,
    length: u64,
    dropped: u64,
}

impl Output {
    pub fn open(path: PathBuf, limit: u64) -> io::Result<Self> {
        let file = File::options().read(true).write(true).open(&path)?;
        Ok(Self { file, path, limit, length: 0, dropped: 0 })
    }

    fn compact(&mut self, bytes: &[u8]) -> io::Result<()> {
        // Leave room for more writes so a busy command does not copy
        // the whole file for each line. Prefer cutting at a line break.
        let total = self.length + bytes.len() as u64;
        // Include the byte before the earliest possible cut, so even
        // a line exactly as long as the limit can be kept whole.
        let start = total - self.limit - 1;
        let mut tail = Vec::new();
        if start < self.length {
            self.file.seek(SeekFrom::Start(start))?;
            self.file.read_to_end(&mut tail)?;
            tail.extend_from_slice(bytes);
        } else {
            tail.extend_from_slice(&bytes[(start - self.length) as usize..]);
        }
        let middle = tail.len() / 2;
        let cut = tail[..middle]
            .iter()
            .rposition(|b| *b == b'\n')
            .or_else(|| tail[..tail.len() - 1].iter().position(|b| *b == b'\n'))
            .map_or(middle, |i| i + 1);
        let kept = &tail[cut..];
        self.dropped += total - kept.len() as u64;
        fs::write(skipped(&self.path), self.dropped.to_string())?;
        self.file.rewind()?;
        self.file.write_all(kept)?;
        self.length = kept.len() as u64;
        self.file.set_len(self.length)
    }
}

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let fits = self.length + bytes.len() as u64 <= self.limit;
        // Windows file locks also exclude ordinary writes.
        if !fits || cfg!(windows) {
            self.file.lock()?;
        }
        let result = if fits {
            self.file.write(bytes).inspect(|n| self.length += *n as u64)
        } else {
            self.compact(bytes).map(|()| bytes.len())
        };
        if !fits || cfg!(windows) {
            self.file.unlock()?;
        }
        result
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
