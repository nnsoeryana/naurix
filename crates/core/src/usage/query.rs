//! The one aggregation behind session, project and global usage. A session view is a report filtered
//! to that session, so the three levels cannot disagree.

use super::price::Prices;
use super::store::UsageStore;
use super::Counts;
use crate::persistence::DbError;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const PAGE_SIZE: usize = 100;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Filter {
    pub workspace_id: Option<String>,
    pub session_id: Option<String>,
    pub since: Option<String>,
    pub until: Option<String>,
    pub agent_id: Option<String>,
    pub model: Option<String>,
    /// Bucket the series by hour instead of by day (both UTC).
    pub hourly: bool,
}

/// Sums of what was reported. `partial` says something was missing, so a sum is a lower bound.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    #[serde(flatten)]
    pub counts: Counts,
    pub total: Option<u64>,
    pub partial: bool,
}

impl Totals {
    fn add(&mut self, c: &Counts) {
        let mut sum = |into: &mut Option<u64>, v: Option<u64>| match v {
            Some(v) => {
                *into = Some(into.unwrap_or(0).saturating_add(v));
                self.total = Some(self.total.unwrap_or(0).saturating_add(v));
            }
            None => self.partial = true,
        };
        sum(&mut self.counts.input, c.input);
        sum(&mut self.counts.output, c.output);
        sum(&mut self.counts.cache_read, c.cache_read);
        sum(&mut self.counts.cache_write, c.cache_write);
    }
}

/// Estimated USD. `partial`: some usage had no price or no count and is not included.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Cost {
    pub usd: Option<f64>,
    pub partial: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Group {
    pub key: String,
    pub name: String,
    pub totals: Totals,
}

/// One prompt (per model) in one session.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub at: String,
    pub project: String,
    pub session_id: String,
    pub session: String,
    pub agent_id: String,
    pub model: Option<String>,
    /// 1-based position of the prompt in its session; `None` when the log did not say.
    pub prompt: Option<u32>,
    pub totals: Totals,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub totals: Totals,
    pub sessions: u64,
    pub cost: Cost,
    pub by_agent: Vec<Group>,
    pub by_model: Vec<Group>,
    pub by_project: Vec<Group>,
    /// Oldest first; `name` is the UTC day or hour.
    pub series: Vec<Group>,
    /// Newest first, one page.
    pub rows: Vec<Row>,
    pub more: bool,
    /// Every agent and model with any usage, for the filter lists.
    pub agents: Vec<String>,
    pub models: Vec<String>,
    /// Set when the filter names a session.
    pub duration_secs: Option<i64>,
}

#[derive(Default)]
struct Groups(BTreeMap<String, (String, Totals)>);

impl Groups {
    fn add(&mut self, key: &str, name: &str, c: &Counts) {
        let e = self
            .0
            .entry(key.into())
            .or_insert_with(|| (name.into(), Totals::default()));
        e.1.add(c);
    }

    fn list(self) -> Vec<Group> {
        self.0
            .into_iter()
            .map(|(key, (name, totals))| Group { key, name, totals })
            .collect()
    }

    fn largest_first(self) -> Vec<Group> {
        let mut v = self.list();
        v.sort_by_key(|g| std::cmp::Reverse(g.totals.total));
        v
    }
}

impl UsageStore<'_> {
    pub fn report(&self, f: &Filter, prices: &Prices, page: u32) -> Result<Report, DbError> {
        let c = self.db.c();
        let mut numbers: HashMap<(String, String), u32> = HashMap::new();
        {
            let mut st = c.prepare(
                "SELECT session_id, prompt_id FROM usage_events WHERE prompt_id IS NOT NULL
                 GROUP BY session_id, prompt_id ORDER BY session_id, MIN(at)",
            )?;
            let mut last = (String::new(), 0u32);
            for row in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                let (s, p) = row?;
                last = if last.0 == s {
                    (s.clone(), last.1 + 1)
                } else {
                    (s.clone(), 1)
                };
                numbers.insert((s, p), last.1);
            }
        }
        let distinct = |column: &str| -> Result<Vec<String>, DbError> {
            let mut st = c.prepare(&format!(
                "SELECT DISTINCT {column} FROM usage_events WHERE {column} IS NOT NULL ORDER BY 1"
            ))?;
            let v = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
            Ok(v)
        };
        let mut report = Report {
            agents: distinct("agent_id")?,
            models: distinct("model")?,
            ..Report::default()
        };
        if let Some(s) = &f.session_id {
            report.duration_secs = c
                .query_row(
                    "SELECT strftime('%s', COALESCE(ended_at, 'now')) - strftime('%s', started_at) FROM sessions WHERE id = ?1",
                    [s],
                    |r| r.get(0),
                )
                .unwrap_or(None);
        }

        let mut st = c.prepare(
            "SELECT u.session_id, s.title, u.workspace_id, w.name, u.agent_id, u.model, u.at, u.prompt_id,
                    u.input, u.output, u.cache_read, u.cache_write
             FROM usage_events u JOIN sessions s ON s.id = u.session_id JOIN workspaces w ON w.id = u.workspace_id
             WHERE (?1 IS NULL OR u.workspace_id = ?1) AND (?2 IS NULL OR u.session_id = ?2)
               AND (?3 IS NULL OR u.at >= ?3) AND (?4 IS NULL OR u.at < ?4)
               AND (?5 IS NULL OR u.agent_id = ?5) AND (?6 IS NULL OR u.model = ?6)",
        )?;
        let mut found = st.query(params![
            f.workspace_id,
            f.session_id,
            f.since,
            f.until,
            f.agent_id,
            f.model
        ])?;
        let (mut agents, mut models, mut projects, mut series) = (
            Groups::default(),
            Groups::default(),
            Groups::default(),
            Groups::default(),
        );
        let mut rows: BTreeMap<(String, String, String), Row> = BTreeMap::new();
        let mut sessions = BTreeSet::new();
        let (mut usd, mut priced, mut unpriced) = (0.0, false, false);
        while let Some(r) = found.next()? {
            let n = |i: usize| -> rusqlite::Result<Option<u64>> {
                Ok(r.get::<_, Option<i64>>(i)?
                    .and_then(|v| u64::try_from(v).ok()))
            };
            let counts = Counts {
                input: n(8)?,
                output: n(9)?,
                cache_read: n(10)?,
                cache_write: n(11)?,
            };
            let (session, title, ws, project): (String, String, String, String) =
                (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
            let (agent, model, at): (String, Option<String>, String) =
                (r.get(4)?, r.get(5)?, r.get(6)?);
            let prompt_id: Option<String> = r.get(7)?;
            report.totals.add(&counts);
            match prices.cost(model.as_deref(), &counts) {
                Some(v) => {
                    usd += v;
                    priced = true;
                    unpriced |= [
                        counts.input,
                        counts.output,
                        counts.cache_read,
                        counts.cache_write,
                    ]
                    .contains(&None);
                }
                None => unpriced = true,
            }
            let model_name = model.clone().unwrap_or_else(|| "Not reported".into());
            agents.add(&agent, &agent, &counts);
            models.add(&model_name, &model_name, &counts);
            projects.add(&ws, &project, &counts);
            let bucket = at.get(..if f.hourly { 13 } else { 10 }).unwrap_or(&at);
            series.add(bucket, bucket, &counts);
            sessions.insert(session.clone());
            let number = prompt_id
                .as_ref()
                .and_then(|p| numbers.get(&(session.clone(), p.clone())).copied());
            let row = rows
                .entry((session.clone(), prompt_id.unwrap_or_default(), model_name))
                .or_insert_with(|| Row {
                    at: at.clone(),
                    project,
                    session_id: session,
                    session: title,
                    agent_id: agent,
                    model,
                    prompt: number,
                    totals: Totals::default(),
                });
            if at < row.at {
                row.at = at;
            }
            row.totals.add(&counts);
        }
        report.sessions = sessions.len() as u64;
        report.cost = Cost {
            usd: priced.then_some(usd),
            partial: priced && unpriced,
        };
        report.by_agent = agents.largest_first();
        report.by_model = models.largest_first();
        report.by_project = projects.largest_first();
        report.series = series.list();
        let mut rows: Vec<Row> = rows.into_values().collect();
        rows.sort_by(|a, b| b.at.cmp(&a.at));
        let skip = page as usize * PAGE_SIZE;
        report.more = rows.len() > skip.saturating_add(PAGE_SIZE);
        report.rows = rows.into_iter().skip(skip).take(PAGE_SIZE).collect();
        Ok(report)
    }
}
