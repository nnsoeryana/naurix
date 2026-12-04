//! Follows one session's log and its subagent logs, reading only what was appended.

use super::claude::Parser;
use super::UsageRecord;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// A longer line is skipped without being held in memory.
const MAX_LINE: usize = 1024 * 1024;

#[derive(Default)]
struct Tail {
    offset: u64,
    partial: Vec<u8>,
    skipping: bool,
    parser: Parser,
}

impl Tail {
    fn read(&mut self, path: &Path, out: &mut Vec<UsageRecord>) -> std::io::Result<()> {
        let mut file = std::fs::File::open(path)?;
        file.seek(SeekFrom::Start(self.offset))?;
        let mut reader = BufReader::new(file);
        loop {
            let buf = reader.fill_buf()?;
            if buf.is_empty() {
                return Ok(());
            }
            let newline = buf.iter().position(|b| *b == b'\n');
            let take = newline.map_or(buf.len(), |i| i + 1);
            if !self.skipping {
                if self.partial.len() + take > MAX_LINE {
                    self.skipping = true;
                    self.partial.clear();
                } else {
                    self.partial.extend_from_slice(&buf[..take]);
                }
            }
            reader.consume(take);
            self.offset += take as u64;
            if newline.is_some() {
                if !self.skipping {
                    if let Ok(line) = std::str::from_utf8(&self.partial) {
                        out.extend(self.parser.line(line.trim_end()));
                    }
                }
                self.partial.clear();
                self.skipping = false;
            }
        }
    }
}

pub struct LogFollower {
    projects_dir: PathBuf,
    log_id: String,
    main: Option<PathBuf>,
    tails: HashMap<PathBuf, Tail>,
}

impl LogFollower {
    pub fn new(projects_dir: PathBuf, log_id: String) -> Self {
        Self {
            projects_dir,
            log_id,
            main: None,
            tails: HashMap::new(),
        }
    }

    /// New records since the last call. The project folder is searched, not guessed.
    pub fn poll(&mut self) -> Vec<UsageRecord> {
        let name = format!("{}.jsonl", self.log_id);
        if self.main.is_none() {
            self.main = std::fs::read_dir(&self.projects_dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|d| d.path().join(&name))
                .find(|p| p.is_file());
        }
        let Some(main) = self.main.clone() else {
            return Vec::new();
        };
        let mut paths = vec![main.clone()];
        let subagents = main.with_extension("").join("subagents");
        paths.extend(
            std::fs::read_dir(subagents)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "jsonl")),
        );
        let mut out = Vec::new();
        for p in paths {
            // An unreadable file reports nothing; the next poll tries again.
            let _ = self.tails.entry(p.clone()).or_default().read(&p, &mut out);
        }
        out
    }
}
