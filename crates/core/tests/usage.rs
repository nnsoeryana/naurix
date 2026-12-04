use naurix_core::persistence::{Db, SessionKind};
use naurix_core::usage::{claude::Parser, follow::LogFollower, store::UsageStore, UsageRecord};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

const FIXTURE: &str = include_str!("fixtures/usage/session.jsonl");

fn records() -> Vec<UsageRecord> {
    let mut p = Parser::default();
    FIXTURE.lines().filter_map(|l| p.line(l)).collect()
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("naurix-usage-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("proj")).unwrap();
    d
}

#[test]
fn repeated_lines_count_once() {
    let by_id: BTreeMap<_, _> = records()
        .into_iter()
        .map(|r| (r.message_id.clone(), r))
        .collect();
    assert_eq!(by_id.len(), 2);
    assert_eq!(by_id["m1"].counts.output, Some(10));
}

#[test]
fn missing_count_is_none_not_zero() {
    let r = records().pop().unwrap();
    assert_eq!(
        (r.counts.input, r.counts.cache_read, r.counts.cache_write),
        (Some(5), None, None)
    );
}

#[test]
fn replies_belong_to_the_latest_prompt_id() {
    let r = records();
    assert_eq!(r[0].prompt_id.as_deref(), Some("p1"));
    assert_eq!(r.last().unwrap().prompt_id.as_deref(), Some("p2"));
}

#[test]
fn no_content_in_records() {
    assert!(!format!("{:?}", records()).contains("SECRET-PROMPT"));
}

fn db_with_session() -> (Db, String, String) {
    let db = Db::open_in_memory().unwrap();
    let root = std::env::temp_dir();
    let ws = db.create_workspace(root.to_str().unwrap()).unwrap().id;
    let s = db
        .insert_session(&ws, SessionKind::Agent, "a", Some("claude-code"), None)
        .unwrap();
    (db, ws, s)
}

fn rows(db: &Db) -> i64 {
    db.c_for_test()
        .query_row("SELECT COUNT(*) FROM usage_events", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn upsert_twice_keeps_one_row_and_workspace_removal_deletes_it() {
    let (db, ws, s) = db_with_session();
    let r = records().remove(0);
    let store = UsageStore::new(&db);
    store.upsert(&s, &ws, "claude-code", &r).unwrap();
    store.upsert(&s, &ws, "claude-code", &r).unwrap();
    assert_eq!(rows(&db), 1);
    db.remove_workspace(&ws).unwrap();
    assert_eq!(rows(&db), 0);
}

const LINE: &str = r#"{"type":"assistant","timestamp":"t","message":{"id":"ID","model":"m","usage":{"input_tokens":1}}}"#;

#[test]
fn follower_reads_each_line_once_including_subagents_and_survives_junk() {
    let d = temp("follow");
    let mut f = LogFollower::new(d.clone(), "abc".into());
    assert!(f.poll().is_empty());
    let path = d.join("proj/abc.jsonl");
    let mut file = std::fs::File::create(&path).unwrap();
    let (head, tail) = LINE.split_at(20);
    write!(file, "{head}").unwrap();
    assert!(f.poll().is_empty());
    writeln!(file, "{}", tail.replace("ID", "one")).unwrap();
    assert_eq!(f.poll().len(), 1);
    assert!(f.poll().is_empty());
    writeln!(file, "{}", "x".repeat(3 * 1024 * 1024)).unwrap();
    writeln!(file, "{}", LINE.replace("ID", "two")).unwrap();
    assert_eq!(f.poll()[0].message_id, "two");
    std::fs::create_dir_all(d.join("proj/abc/subagents")).unwrap();
    std::fs::write(
        d.join("proj/abc/subagents/agent-1.jsonl"),
        format!("{}\n", LINE.replace("ID", "sub")),
    )
    .unwrap();
    assert_eq!(f.poll()[0].message_id, "sub");
    let _ = std::fs::remove_dir_all(d);
}
