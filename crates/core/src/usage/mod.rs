//! Token usage reported by agents (ADR 0033). No Tauri dependency.
//!
//! Only counts, model, time and ids leave the parser. Prompts, answers and tool input, which the
//! agent's log also holds, are never kept.

pub mod claude;
pub mod follow;
pub mod store;

use serde::Serialize;

/// `None` means "not reported", never zero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub input: Option<u64>,
    pub output: Option<u64>,
    pub cache_read: Option<u64>,
    pub cache_write: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRecord {
    pub message_id: String,
    pub model: Option<String>,
    pub at: String,
    pub prompt_id: Option<String>,
    pub counts: Counts,
}
