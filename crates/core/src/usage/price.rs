//! Estimated cost (ADR 0033). Prices are the user's to edit; this is never a bill.

use super::Counts;
use crate::persistence::{Db, DbError};
use serde::{Deserialize, Serialize};

const KEY: &str = "usage.prices";

/// USD per million tokens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Price {
    pub model: String,
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prices {
    pub as_of: String,
    pub list: Vec<Price>,
}

impl Default for Prices {
    /// From https://platform.claude.com/docs/en/about-claude/pricing, read 2026-12-04. Cache write is
    /// the 5-minute rate. Haiku 5.5 is left out: its price depends on the prompt's size.
    fn default() -> Self {
        let p = |model: &str, input, output, cache_read, cache_write| Price {
            model: model.into(),
            input,
            output,
            cache_read,
            cache_write,
        };
        Self {
            as_of: "2026-12-04".into(),
            list: vec![
                p("claude-fable-5-2", 8.0, 40.0, 0.20, 10.0),
                p("claude-opus-5-5", 4.0, 20.0, 0.20, 5.0),
                p("claude-sonnet-5-5", 2.0, 10.0, 0.10, 2.5),
                p("claude-haiku-4-5-20251001", 1.0, 5.0, 0.10, 1.25),
            ],
        }
    }
}

impl Prices {
    pub fn load(db: &Db) -> Self {
        db.get_setting(KEY)
            .ok()
            .flatten()
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, db: &Db) -> Result<(), DbError> {
        let ok = |v: f64| v.is_finite() && (0.0..=1_000_000.0).contains(&v);
        let valid = self.list.len() <= 200
            && self.as_of.len() <= 32
            && self.list.iter().all(|p| {
                !p.model.trim().is_empty()
                    && p.model.len() <= 128
                    && [p.input, p.output, p.cache_read, p.cache_write]
                        .into_iter()
                        .all(ok)
            });
        if !valid {
            return Err(DbError::Invalid(
                "Each price needs a model name and amounts of zero or more.".into(),
            ));
        }
        let json = serde_json::to_string(self).map_err(|e| DbError::Invalid(e.to_string()))?;
        db.set_setting(KEY, &json)
    }

    /// Cost of the reported counts, or `None` for a model without a price.
    pub fn cost(&self, model: Option<&str>, c: &Counts) -> Option<f64> {
        let p = self.list.iter().find(|p| Some(p.model.as_str()) == model)?;
        let part = |n: Option<u64>, rate: f64| n.unwrap_or(0) as f64 * rate / 1e6;
        Some(
            part(c.input, p.input)
                + part(c.output, p.output)
                + part(c.cache_read, p.cache_read)
                + part(c.cache_write, p.cache_write),
        )
    }
}
