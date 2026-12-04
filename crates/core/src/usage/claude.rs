//! Reads one line of a Claude Code session log. The structs declare only what is kept, so serde
//! skips content without building a value from it.

use super::{Counts, UsageRecord};
use serde::Deserialize;

/// Longer ids, model names or times are not real ones and are dropped.
const MAX_FIELD: usize = 128;

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(rename = "promptId")]
    prompt_id: Option<String>,
    timestamp: Option<String>,
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Usage {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
    cache_creation_input_tokens: Option<u64>,
}

/// One per log file: remembers which prompt the following replies belong to.
#[derive(Default)]
pub struct Parser {
    prompt_id: Option<String>,
}

fn short(s: Option<String>) -> Option<String> {
    s.filter(|s| !s.is_empty() && s.len() <= MAX_FIELD)
}

impl Parser {
    /// A repeated `message_id` is returned again; storage keeps the latest.
    pub fn line(&mut self, line: &str) -> Option<UsageRecord> {
        let l: Line = serde_json::from_str(line).ok()?;
        match l.kind.as_deref()? {
            "user" => {
                if let Some(p) = short(l.prompt_id) {
                    self.prompt_id = Some(p);
                }
                None
            }
            "assistant" => {
                let m = l.message?;
                let u = m.usage?;
                let counts = Counts {
                    input: u.input_tokens,
                    output: u.output_tokens,
                    cache_read: u.cache_read_input_tokens,
                    cache_write: u.cache_creation_input_tokens,
                };
                // Nothing reported, or nothing used (a locally written error reply).
                if [
                    counts.input,
                    counts.output,
                    counts.cache_read,
                    counts.cache_write,
                ]
                .iter()
                .all(|c| c.unwrap_or(0) == 0)
                {
                    return None;
                }
                Some(UsageRecord {
                    message_id: short(m.id)?,
                    model: short(m.model),
                    at: short(l.timestamp)?,
                    prompt_id: self.prompt_id.clone(),
                    counts,
                })
            }
            _ => None,
        }
    }
}
