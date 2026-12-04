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

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[cfg(unix)]
#[test]
fn only_claude_adds_a_session_id_and_never_over_an_existing_choice() {
    let claude = naurix_core::agents::adapter_for("claude-code").unwrap();
    assert_eq!(
        claude.usage_args(&[]),
        Some(args(&[
            "--session-id",
            naurix_core::usage::LOG_ID_PLACEHOLDER
        ]))
    );
    for own in [
        "--session-id",
        "--resume",
        "-r",
        "--continue",
        "-c",
        "--resume=x",
    ] {
        assert_eq!(claude.usage_args(&args(&[own])), None, "{own}");
    }
    assert!(Db::open_in_memory()
        .map(|db| naurix_core::settings::get(&db)
            .unwrap()
            .agents
            .usage_tracking
            .is_empty())
        .unwrap());
}

#[test]
fn log_id_replaces_the_placeholder_and_is_unique() {
    let a = args(&["--session-id", naurix_core::usage::LOG_ID_PLACEHOLDER]);
    let (bound, id) = naurix_core::usage::bind_log_id(&a);
    let id = id.unwrap();
    assert_eq!(bound[1], id);
    assert_eq!(
        id.split('-').map(str::len).collect::<Vec<_>>(),
        [8, 4, 4, 4, 12]
    );
    assert_ne!(Some(id), naurix_core::usage::bind_log_id(&a).1);
    assert_eq!(
        naurix_core::usage::bind_log_id(&args(&["x"])),
        (args(&["x"]), None)
    );
}

#[cfg(unix)]
#[test]
fn a_running_session_stores_usage_written_just_before_it_exits() {
    use naurix_core::session::{SessionLaunch, SessionManager};
    let d = temp("watch");
    let db = std::sync::Arc::new(Db::open_in_memory().unwrap());
    let ws = db.create_workspace(d.to_str().unwrap()).unwrap().id;
    let hub = std::sync::Arc::new(SessionManager::new(
        db.clone(),
        std::time::Duration::from_secs(1),
    ));
    let log = d.join("proj/log.jsonl");
    let script = format!("sleep 0.2; echo '{}' > '{}'", LINE, log.display());
    let launch = SessionLaunch {
        program: "/bin/sh".into(),
        args: args(&["-c", &script]),
        env: vec![],
        kind: SessionKind::Agent,
        title: "a".into(),
        adapter_id: Some("claude-code".into()),
        approval_id: None,
        worktree_id: None,
        cwd: None,
    };
    let id = hub.start(&ws, launch, 24, 80, |_| false).unwrap();
    hub.watch_usage(id, LogFollower::new(d.clone(), "log".into()))
        .unwrap();
    for _ in 0..100 {
        if rows(&db) == 1 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert_eq!(rows(&db), 1);
    assert!(!hub.list()[0].record_id.is_empty());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn one_report_serves_every_level_with_filters_partial_totals_and_cost() {
    use naurix_core::usage::{price::Prices, query::Filter};
    let (db, ws, s) = db_with_session();
    let store = UsageStore::new(&db);
    let mut recs = records();
    recs[0].model = Some("claude-sonnet-5-5".into());
    for r in &recs {
        store.upsert(&s, &ws, "claude-code", r).unwrap();
    }
    let p = Prices::default();
    let all = store.report(&Filter::default(), &p, 0).unwrap();
    let one = store
        .report(
            &Filter {
                session_id: Some(s.clone()),
                ..Filter::default()
            },
            &p,
            0,
        )
        .unwrap();
    assert_eq!(all.totals, one.totals);
    assert_eq!(all.totals.counts.input, Some(7));
    assert_eq!(all.totals.counts.cache_read, Some(100));
    assert!(
        all.totals.partial,
        "the second reply reports no cache counts"
    );
    assert_eq!(all.sessions, 1);
    assert_eq!(
        all.rows.iter().map(|r| r.prompt).collect::<Vec<_>>(),
        [Some(2), Some(1)]
    );
    assert!(all.cost.usd.unwrap() > 0.0 && all.cost.partial);
    for f in [
        Filter {
            model: Some("model-b".into()),
            ..Filter::default()
        },
        Filter {
            since: Some("2026-12-04T01:04".into()),
            ..Filter::default()
        },
    ] {
        let r = store.report(&f, &p, 0).unwrap();
        assert_eq!(r.totals.total, Some(12));
        assert_eq!(r.cost.usd, None, "model-b has no price");
    }
    let none = store
        .report(
            &Filter {
                agent_id: Some("x".into()),
                ..Filter::default()
            },
            &p,
            0,
        )
        .unwrap();
    assert_eq!(none.totals.total, None);
}

#[test]
fn bad_prices_are_rejected() {
    use naurix_core::usage::price::Prices;
    let db = Db::open_in_memory().unwrap();
    for bad in [-1.0, f64::NAN] {
        let mut p = Prices::default();
        p.list[0].input = bad;
        assert!(p.save(&db).is_err());
    }
    assert_eq!(Prices::load(&db), Prices::default());
}

#[test]
fn a_reply_that_used_no_tokens_is_not_recorded() {
    let line = r#"{"type":"assistant","timestamp":"t","message":{"id":"e","model":"<synthetic>","usage":{"input_tokens":0,"output_tokens":0,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}"#;
    assert_eq!(Parser::default().line(line), None);
}
