//! Knowledge storage root (ADR 0034): resolution, workspace folders, moving the root and recovery.
use naurix_core::persistence::{new_id, Db};
use naurix_core::storage::{RootState, StorageError, StorageManager, MARKER, SETTING_KEY};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nx-storage-{tag}-{}", new_id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::canonicalize(d).unwrap()
}

/// A manager over an in-memory database and a fresh app home.
fn setup(tag: &str) -> (Arc<Db>, StorageManager, PathBuf) {
    let db = Arc::new(Db::open_in_memory().unwrap());
    let home = tmpdir(tag);
    (db.clone(), StorageManager::new(db, home.clone()), home)
}

fn configure(db: &Db, path: &Path, root_id: &str) {
    let v = serde_json::json!({ "path": path.to_string_lossy(), "rootId": root_id });
    db.set_setting(SETTING_KEY, &v.to_string()).unwrap();
}

fn root_id(root: &Path) -> String {
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(MARKER)).unwrap()).unwrap();
    v["rootId"].as_str().unwrap().to_string()
}

#[test]
fn the_default_root_is_created_on_first_use_with_a_marker() {
    let (_db, sm, home) = setup("default");
    let s = sm.status().unwrap();
    assert!(s.is_default);
    assert_eq!(s.state, RootState::Uninitialized);
    assert!(
        !home.join("knowledge").exists(),
        "status must not create anything"
    );

    let root = sm.root().unwrap();
    assert_eq!(root, home.join("knowledge"));
    assert!(!root_id(&root).is_empty());
    assert_eq!(sm.status().unwrap().state, RootState::Ready);
}

#[test]
fn a_missing_configured_root_is_unavailable_and_never_created() {
    let (db, sm, home) = setup("missing");
    let gone = home.join("Volumes-SSD").join("knowledge");
    configure(&db, &gone, "r1");
    assert_eq!(sm.status().unwrap().state, RootState::Unavailable);
    assert!(matches!(sm.root(), Err(StorageError::Unavailable(_))));
    assert!(!gone.exists() && !gone.parent().unwrap().exists());
}

#[test]
fn a_folder_with_another_marker_or_none_is_not_naurix() {
    let (db, sm, home) = setup("foreign");
    let other = home.join("other");
    std::fs::create_dir_all(&other).unwrap();
    configure(&db, &other, "expected");
    assert_eq!(sm.status().unwrap().state, RootState::NotNaurix);
    std::fs::write(
        other.join(MARKER),
        r#"{"format":1,"rootId":"someone-else"}"#,
    )
    .unwrap();
    assert_eq!(sm.status().unwrap().state, RootState::NotNaurix);
    std::fs::write(other.join(MARKER), r#"{"format":1,"rootId":"expected"}"#).unwrap();
    assert_eq!(sm.status().unwrap().state, RootState::Ready);
}

#[cfg(unix)]
#[test]
fn a_read_only_root_is_reported() {
    let (_db, sm, _home) = setup("ro");
    let root = sm.root().unwrap();
    let ro = std::fs::metadata(&root).unwrap().permissions();
    let mut p = ro.clone();
    p.set_readonly(true);
    std::fs::set_permissions(&root, p).unwrap();
    let state = sm.status().unwrap().state;
    std::fs::set_permissions(&root, ro).unwrap();
    assert_eq!(state, RootState::ReadOnly);
}

#[test]
fn workspace_folders_carry_a_manifest_without_paths() {
    let (db, sm, home) = setup("ws");
    let proj = tmpdir("ws-proj");
    let w = db.create_workspace(proj.to_str().unwrap()).unwrap();
    let dir = sm.workspace_dir(&w.id).unwrap();
    assert_eq!(dir, home.join("knowledge/workspaces").join(&w.id));
    assert!(dir.join("knowledge").is_dir());
    let manifest = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    assert_eq!(v["workspaceId"], w.id.as_str());
    assert!(
        !manifest.contains(proj.to_str().unwrap()),
        "no absolute path in the manifest"
    );
    assert!(
        std::fs::read_dir(&proj).unwrap().next().is_none(),
        "nothing written into the project"
    );

    assert!(sm.global_dir().unwrap().ends_with("global/knowledge"));
    assert!(matches!(
        sm.workspace_dir("unknown"),
        Err(StorageError::Db(_))
    ));
}

/// A default root with one workspace folder and a nested file, ready to move.
fn populated(tag: &str) -> (Arc<Db>, StorageManager, PathBuf) {
    let (db, sm, home) = setup(tag);
    let w = db
        .create_workspace(tmpdir(&format!("{tag}-proj")).to_str().unwrap())
        .unwrap();
    let dir = sm.workspace_dir(&w.id).unwrap();
    std::fs::write(dir.join("knowledge/note.md"), "# hello\n").unwrap();
    sm.global_dir().unwrap();
    (db, sm, home)
}

#[test]
fn moving_copies_verifies_switches_and_keeps_the_old_root() {
    let (_db, sm, home) = populated("move");
    let old = sm.root().unwrap();
    let id = root_id(&old);
    let dest = tmpdir("move-dest");
    let mut phases = vec![];
    let r = sm.migrate(&dest, &mut |p| phases.push(p.phase)).unwrap();

    assert_eq!(r.new_root, dest.to_string_lossy());
    assert_eq!(r.old_root, home.join("knowledge").to_string_lossy());
    assert_eq!(r.files, 2); // manifest.json and note.md
    assert!(
        phases.contains(&"copying")
            && phases.contains(&"verifying")
            && phases.contains(&"switching")
    );
    assert_eq!(sm.root().unwrap(), dest);
    assert_eq!(root_id(&dest), id, "the root keeps its identity");
    let s = sm.status().unwrap();
    assert!(!s.is_default && s.state == RootState::Ready);
    assert!(old.join(MARKER).exists(), "the old root is never deleted");
    let moved: Vec<_> = walk_names(&dest);
    assert!(moved.iter().any(|n| n.ends_with("note.md")));
    assert!(!moved
        .iter()
        .any(|n| n.contains(".naurix-incoming") || n.ends_with(".lock")));
}

fn walk_names(root: &Path) -> Vec<String> {
    naurix_core::fsutil::walk(root)
        .unwrap()
        .into_iter()
        .map(|e| e.rel.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn unsafe_destinations_are_refused_before_anything_changes() {
    let (db, sm, _home) = populated("refuse");
    let root = sm.root().unwrap();
    let inside = root.join("sub");
    std::fs::create_dir_all(&inside).unwrap();
    let not_empty = tmpdir("refuse-full");
    std::fs::write(not_empty.join("x"), "x").unwrap();
    let repo = tmpdir("refuse-repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::create_dir_all(repo.join("k")).unwrap();
    let ws = db.list_workspaces().unwrap()[0].root_path.clone();
    let in_ws = Path::new(&ws).join("k");
    std::fs::create_dir_all(&in_ws).unwrap();

    for dest in [
        inside.clone(),
        not_empty,
        repo.join("k"),
        in_ws,
        root.parent().unwrap().to_path_buf(),
        PathBuf::from("relative"),
    ] {
        let r = sm.migrate(&dest, &mut |_| {});
        assert!(
            matches!(r, Err(StorageError::Refused(_))),
            "{} should be refused",
            dest.display()
        );
    }
    std::fs::remove_dir(&inside).unwrap();
    assert!(sm.status().unwrap().is_default, "the setting never changed");
    assert_eq!(
        db.c_for_test()
            .query_row("SELECT COUNT(*) FROM storage_migrations", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn a_failure_midway_leaves_the_old_root_in_use_and_cleans_up() {
    let (db, sm, _home) = populated("fail");
    let old = sm.root().unwrap();
    let dest = tmpdir("fail-dest");
    let r = sm.migrate_with(&dest, &mut |_| {}, &|n| {
        if n == 1 {
            Err(std::io::Error::other("drive disconnected"))
        } else {
            Ok(())
        }
    });
    assert!(matches!(r, Err(StorageError::Io(_))));
    assert_eq!(sm.root().unwrap(), old);
    assert!(
        std::fs::read_dir(&dest).unwrap().next().is_none(),
        "nothing left in the destination"
    );
    assert!(!old.join(".lock").exists());
    let (state, error): (String, String) = db
        .c_for_test()
        .query_row("SELECT state, error FROM storage_migrations", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!((state.as_str(), error.as_str()), ("failed", "copy_failed"));
    // The same destination can be used again afterwards.
    assert!(sm.migrate(&dest, &mut |_| {}).is_ok());
}

#[test]
fn recovery_rolls_back_an_interrupted_move() {
    let (db, sm, _home) = populated("recover");
    let old = sm.root().unwrap();
    let dest = tmpdir("recover-dest");
    let incoming = dest.join(".naurix-incoming-m1");
    std::fs::create_dir_all(incoming.join("workspaces")).unwrap();
    std::fs::write(old.join(".lock"), "").unwrap();
    db.c_for_test().execute(
        "INSERT INTO storage_migrations (id, source, destination, state, started_at) VALUES ('m1', ?1, ?2, 'copying', 'now')",
        [old.to_string_lossy(), dest.to_string_lossy()],
    ).unwrap();

    assert_eq!(sm.recover(), 1);
    assert!(!incoming.exists() && !old.join(".lock").exists());
    assert_eq!(sm.root().unwrap(), old);
    let state: String = db
        .c_for_test()
        .query_row("SELECT state FROM storage_migrations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(state, "failed");
    assert_eq!(sm.recover(), 0, "nothing left to recover");
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_in_the_root_is_refused() {
    let (_db, sm, _home) = populated("link");
    let root = sm.root().unwrap();
    naurix_core::platform::symlink_dir(&std::env::temp_dir(), &root.join("global/link")).unwrap();
    let r = sm.migrate(&tmpdir("link-dest"), &mut |_| {});
    assert!(matches!(r, Err(StorageError::Refused(m)) if m.contains("symbolic link")));
}

#[test]
fn going_back_to_the_default_moves_or_only_forgets() {
    // Usable custom root: contents move back into an empty default.
    let (_db, sm, home) = populated("back");
    let dest = tmpdir("back-dest");
    sm.migrate(&dest, &mut |_| {}).unwrap();
    std::fs::rename(home.join("knowledge"), home.join("knowledge-old")).unwrap();
    let r = sm.use_default(&mut |_| {}).unwrap().unwrap();
    assert_eq!(r.new_root, home.join("knowledge").to_string_lossy());
    assert!(sm.status().unwrap().is_default);

    // Unavailable custom root: only the setting is cleared.
    let (db, sm, _home) = setup("back-gone");
    configure(&db, Path::new("/nonexistent-naurix-drive/k"), "r1");
    assert!(sm.use_default(&mut |_| {}).unwrap().is_none());
    assert!(sm.status().unwrap().is_default);
}

#[test]
fn a_second_move_while_one_runs_is_refused() {
    let (_db, sm, _home) = populated("twice");
    let root = sm.root().unwrap();
    std::fs::write(root.join(".lock"), "").unwrap(); // as left by another instance
    let r = sm.migrate(&tmpdir("twice-dest"), &mut |_| {});
    assert!(matches!(r, Err(StorageError::Refused(m)) if m.contains("locked")));
    assert!(
        root.join(".lock").exists(),
        "another instance's lock is not removed"
    );
}
