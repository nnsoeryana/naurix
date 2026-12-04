//! Token usage reported by agents (ADR 0033). No Tauri dependency.
//!
//! Only counts, model, time and ids leave the parser. Prompts, answers and tool input, which the
//! agent's log also holds, are never kept.

pub mod claude;
pub mod follow;
pub mod price;
pub mod query;
pub mod store;

use crate::persistence::{iso8601_utc_now, new_id};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Stands in for the log id inside launch arguments, so the reviewed (fingerprinted) command is the
/// same from one launch to the next.
pub const LOG_ID_PLACEHOLDER: &str = "{naurix-usage-log}";

/// Arguments that already choose a session; Naurix then adds none and reports no usage.
const SESSION_FLAGS: [&str; 5] = ["--session-id", "--resume", "-r", "--continue", "-c"];

pub fn chooses_session(args: &[String]) -> bool {
    args.iter()
        .any(|a| SESSION_FLAGS.contains(&a.split('=').next().unwrap_or_default()))
}

/// A fresh UUID-shaped id. An identifier, not a secret.
pub fn new_log_id() -> String {
    let d = Sha256::digest(format!("{}{}", new_id(), iso8601_utc_now()));
    let mut h: String = d.iter().take(16).map(|b| format!("{b:02x}")).collect();
    h.replace_range(12..13, "4");
    h.replace_range(16..17, "8");
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

/// Replace the placeholder with a new id. `None` when the arguments ask for no usage log.
pub fn bind_log_id(args: &[String]) -> (Vec<String>, Option<String>) {
    if !args.iter().any(|a| a == LOG_ID_PLACEHOLDER) {
        return (args.to_vec(), None);
    }
    let id = new_log_id();
    let args = args
        .iter()
        .map(|a| {
            if a == LOG_ID_PLACEHOLDER {
                id.clone()
            } else {
                a.clone()
            }
        })
        .collect();
    (args, Some(id))
}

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
