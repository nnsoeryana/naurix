//! The `usage_events` table: one row per reply, keyed by session and message id.

use super::UsageRecord;
use crate::persistence::{Db, DbError};
use rusqlite::params;

pub struct UsageStore<'a> {
    pub(super) db: &'a Db,
}

impl<'a> UsageStore<'a> {
    pub fn new(db: &'a Db) -> Self {
        Self { db }
    }

    pub fn upsert(
        &self,
        session_id: &str,
        workspace_id: &str,
        agent_id: &str,
        r: &UsageRecord,
    ) -> Result<(), DbError> {
        let n = |v: Option<u64>| v.map(|v| i64::try_from(v).unwrap_or(i64::MAX));
        self.db.c().execute(
            "INSERT INTO usage_events (session_id, workspace_id, agent_id, message_id, model, at, prompt_id, input, output, cache_read, cache_write)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(session_id, message_id) DO UPDATE SET input = ?8, output = ?9, cache_read = ?10, cache_write = ?11",
            params![session_id, workspace_id, agent_id, r.message_id, r.model, r.at, r.prompt_id,
                n(r.counts.input), n(r.counts.output), n(r.counts.cache_read), n(r.counts.cache_write)],
        )?;
        Ok(())
    }
}
