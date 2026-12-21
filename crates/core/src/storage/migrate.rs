//! Moving the knowledge root (ADR 0034 §5): preflight, journal, copy into an incoming folder, verify
//! by SHA-256, move into place, write the marker last, then switch the setting in one transaction.
//! The old root is never deleted. `recover` finishes or rolls back a move interrupted by a crash.

use super::{
    io, read_marker, writable, write_marker, Configured, StorageError, StorageManager, LOCK, MARKER,
};
use crate::fsutil::{sha256_file, walk, Entry};
use crate::memory::inside_git_repo;
use crate::persistence::{iso8601_utc_now, new_id};
use crate::platform::{create_private_dir, create_private_file, free_space};
use rusqlite::params;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

const INCOMING: &str = ".naurix-incoming-";

/// What a destination looks like before a move.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Validation {
    pub files: u64,
    pub bytes: u64,
    /// Reasons to think twice that do not block the move.
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub phase: &'static str,
    pub done: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationResult {
    pub new_root: String,
    /// The previous root, left in place for the user to remove when they are sure.
    pub old_root: String,
    pub files: u64,
    pub bytes: u64,
}

/// Clears the "moving" flag and the source lock however the move ends.
struct Guard<'a> {
    m: &'a StorageManager,
    lock: Option<PathBuf>,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if let Some(l) = &self.lock {
            let _ = std::fs::remove_file(l);
        }
        self.m.migrating.store(false, Ordering::SeqCst);
    }
}

impl StorageManager {
    /// Check a destination without changing anything. An `Err` is a refusal with the reason.
    pub fn validate_destination(&self, dest: &Path) -> Result<Validation, StorageError> {
        let src = self.root()?;
        let entries = source_entries(&src)?;
        self.preflight(&src, dest, &entries)
    }

    fn preflight(
        &self,
        src: &Path,
        dest: &Path,
        entries: &[Entry],
    ) -> Result<Validation, StorageError> {
        let refuse = |m: &str| Err(StorageError::Refused(m.to_string()));
        if !dest.is_absolute() {
            return refuse("Choose a folder by its full path.");
        }
        if !dest.is_dir() {
            return refuse("The chosen folder does not exist or is not a folder.");
        }
        let (src_c, dest_c) = (canonical(src)?, canonical(dest)?);
        if src_c == dest_c {
            return refuse("That folder is already the knowledge folder.");
        }
        if dest_c.starts_with(&src_c) || src_c.starts_with(&dest_c) {
            return refuse(
                "The new folder cannot be inside the current knowledge folder, or contain it.",
            );
        }
        if inside_git_repo(&dest_c) {
            return refuse("The chosen folder is inside a Git repository. Knowledge is kept out of repositories so it is never committed by mistake.");
        }
        for w in self.db().list_workspaces()? {
            if dest_c.starts_with(&w.root_path) {
                return refuse(&format!(
                    "The chosen folder is inside the workspace \"{}\". Knowledge is kept out of project folders.",
                    w.name
                ));
            }
        }
        let occupied = std::fs::read_dir(&dest_c)
            .map_err(io)?
            .filter_map(Result::ok)
            .any(|e| e.file_name() != ".DS_Store");
        if occupied {
            return refuse("The chosen folder is not empty. Choose or create an empty folder.");
        }
        if !writable(&dest_c) {
            return refuse("Naurix cannot write to the chosen folder.");
        }
        let files = entries.iter().filter(|e| !e.is_dir).count() as u64;
        let bytes: u64 = entries.iter().map(|e| e.len).sum();
        if let Some(free) = free_space(&dest_c) {
            if free < bytes + bytes / 10 {
                return refuse("There is not enough free space on the chosen drive.");
            }
        }
        let mut warnings = Vec::new();
        if let Some(w) = synced_folder_warning(&dest_c) {
            warnings.push(w);
        }
        Ok(Validation {
            files,
            bytes,
            warnings,
        })
    }

    /// Move the knowledge root to `dest` (an existing, empty folder).
    pub fn migrate(
        &self,
        dest: &Path,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<MigrationResult, StorageError> {
        self.migrate_with(dest, progress, &|_| Ok(()))
    }

    /// [`migrate`](Self::migrate) with a fault hook called before each file is copied (tests use it to
    /// simulate a drive that disappears).
    #[doc(hidden)]
    pub fn migrate_with(
        &self,
        dest: &Path,
        progress: &mut dyn FnMut(Progress),
        fault: &dyn Fn(u64) -> std::io::Result<()>,
    ) -> Result<MigrationResult, StorageError> {
        let src = self.root()?;
        let root_id = read_marker(&src).ok_or_else(|| {
            StorageError::Unavailable("The current knowledge folder has no marker.".into())
        })?;
        if self
            .migrating
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(StorageError::Refused(
                "A move is already in progress.".into(),
            ));
        }
        let mut guard = Guard {
            m: self,
            lock: None,
        };
        let _w = self.write.lock().unwrap();
        let lock = src.join(LOCK);
        create_private_file(&lock).map_err(|_| {
            StorageError::Refused("The knowledge folder is locked by another move (possibly another Naurix window). If none is running, restart Naurix.".into())
        })?;
        guard.lock = Some(lock);

        let entries = source_entries(&src)?;
        let v = self.preflight(&src, dest, &entries)?;
        let dest = canonical(dest)?;
        let id = new_id();
        self.journal_start(&id, &src, &dest, v.files, v.bytes)?;

        let incoming = dest.join(format!("{INCOMING}{id}"));
        match self.copy_verify_place(&src, &dest, &incoming, &entries, &root_id, progress, fault) {
            Ok(()) => {}
            Err((step, e)) => {
                let _ = std::fs::remove_dir_all(&incoming);
                remove_placed(&dest, &entries);
                self.journal_end(&id, "failed", Some(step));
                return Err(e);
            }
        }
        progress(Progress {
            phase: "switching",
            done: 0,
            total: 1,
        });
        self.switch(&id, &dest, &root_id)?;
        Ok(MigrationResult {
            new_root: dest.to_string_lossy().into_owned(),
            old_root: src.to_string_lossy().into_owned(),
            files: v.files,
            bytes: v.bytes,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn copy_verify_place(
        &self,
        src: &Path,
        dest: &Path,
        incoming: &Path,
        entries: &[Entry],
        root_id: &str,
        progress: &mut dyn FnMut(Progress),
        fault: &dyn Fn(u64) -> std::io::Result<()>,
    ) -> Result<(), (&'static str, StorageError)> {
        let files: Vec<&Entry> = entries.iter().filter(|e| !e.is_dir).collect();
        let total = files.len() as u64;
        let copy = |e: StorageError| ("copy_failed", e);
        create_private_dir(incoming).map_err(|e| copy(io(e)))?;
        let mut done = 0;
        for e in entries {
            let to = incoming.join(&e.rel);
            if e.is_dir {
                create_private_dir(&to).map_err(|e| copy(io(e)))?;
                continue;
            }
            fault(done).map_err(|e| copy(io(e)))?;
            std::fs::copy(src.join(&e.rel), &to).map_err(|e| copy(io(e)))?;
            std::fs::File::open(&to)
                .and_then(|f| f.sync_all())
                .map_err(|e| copy(io(e)))?;
            done += 1;
            progress(Progress {
                phase: "copying",
                done,
                total,
            });
        }
        for (i, e) in files.iter().enumerate() {
            let a = sha256_file(&src.join(&e.rel)).map_err(|e| ("verify_failed", io(e)))?;
            let b = sha256_file(&incoming.join(&e.rel)).map_err(|e| ("verify_failed", io(e)))?;
            if a != b {
                return Err((
                    "verify_failed",
                    StorageError::Io(format!(
                        "The copy of {} does not match the original. Nothing was switched.",
                        e.rel.display()
                    )),
                ));
            }
            progress(Progress {
                phase: "verifying",
                done: i as u64 + 1,
                total,
            });
        }
        // Same volume: renames are atomic. The marker comes last, so a folder with a marker is complete.
        let place = |e: StorageError| ("move_failed", e);
        for e in top_level(entries) {
            std::fs::rename(incoming.join(&e.rel), dest.join(&e.rel)).map_err(|e| place(io(e)))?;
        }
        std::fs::remove_dir(incoming).map_err(|e| place(io(e)))?;
        write_marker(dest, root_id).map_err(place)?;
        Ok(())
    }

    fn switch(&self, id: &str, dest: &Path, root_id: &str) -> Result<(), StorageError> {
        let cfg = Configured {
            path: dest.to_path_buf(),
            root_id: root_id.to_string(),
        };
        let value =
            serde_json::json!({ "path": cfg.path.to_string_lossy(), "rootId": cfg.root_id })
                .to_string();
        // Moving into the default folder means "use the default": no setting at all.
        let to_default = std::fs::canonicalize(self.default_root()).ok().as_deref() == Some(dest);
        let now = iso8601_utc_now();
        let mut c = self.db().c();
        let tx = c.transaction().map_err(crate::persistence::DbError::from)?;
        if to_default {
            tx.execute("DELETE FROM settings WHERE key = ?1", params![super::SETTING_KEY])
        } else {
            tx.execute(
                "INSERT INTO settings (key, value_json, updated_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
                params![super::SETTING_KEY, value, now],
            )
        }
        .map_err(crate::persistence::DbError::from)?;
        tx.execute(
            "UPDATE storage_migrations SET state = 'done', finished_at = ?2 WHERE id = ?1",
            params![id, now],
        )
        .map_err(crate::persistence::DbError::from)?;
        tx.commit().map_err(crate::persistence::DbError::from)?;
        Ok(())
    }

    /// Go back to the default root. If the current root is usable its contents are moved there (the
    /// default must be empty or not yet exist); if it is unavailable only the setting is cleared and the
    /// files on the other drive are left as they are.
    pub fn use_default(
        &self,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Option<MigrationResult>, StorageError> {
        let (_, is_default) = self.current()?;
        if is_default {
            return Ok(None);
        }
        let default = self.default_root();
        if self.root().is_err() {
            self.set_configured(None)?;
            return Ok(None);
        }
        let occupied = std::fs::read_dir(&default)
            .map(|mut d| d.any(|e| e.is_ok_and(|e| e.file_name() != ".DS_Store")))
            .unwrap_or(false);
        if occupied {
            return Err(StorageError::Refused(format!(
                "The default folder {} still holds an earlier knowledge folder. Move or remove it first, then try again.",
                default.display()
            )));
        }
        create_private_dir(&default).map_err(io)?;
        self.migrate(&default, progress).map(Some)
    }

    /// Finish or roll back moves interrupted by a crash or quit. Call once at startup. Returns how many
    /// journal rows were resolved.
    pub fn recover(&self) -> usize {
        let rows: Vec<(String, String, String)> = {
            let c = self.db().c();
            let Ok(mut st) = c.prepare(
                "SELECT id, source, destination FROM storage_migrations WHERE state NOT IN ('done', 'failed')",
            ) else {
                return 0;
            };
            st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map(|it| it.filter_map(Result::ok).collect())
                .unwrap_or_default()
        };
        for (id, source, dest) in &rows {
            let _ = std::fs::remove_file(Path::new(source).join(LOCK));
            let _ = std::fs::remove_dir_all(Path::new(dest).join(format!("{INCOMING}{id}")));
            // The setting and the journal switch in one transaction, so an unfinished row never has a
            // switched setting: the old root is still in use and the attempt simply failed.
            self.journal_end(id, "failed", Some("interrupted"));
        }
        rows.len()
    }

    fn journal_start(
        &self,
        id: &str,
        src: &Path,
        dest: &Path,
        files: u64,
        bytes: u64,
    ) -> Result<(), StorageError> {
        self.db()
            .c()
            .execute(
                "INSERT INTO storage_migrations (id, source, destination, state, files_total, bytes_total, started_at) VALUES (?1, ?2, ?3, 'copying', ?4, ?5, ?6)",
                params![id, src.to_string_lossy(), dest.to_string_lossy(), files as i64, bytes as i64, iso8601_utc_now()],
            )
            .map_err(crate::persistence::DbError::from)?;
        Ok(())
    }

    fn journal_end(&self, id: &str, state: &str, error: Option<&str>) {
        let _ = self.db().c().execute(
            "UPDATE storage_migrations SET state = ?2, error = ?3, finished_at = ?4 WHERE id = ?1",
            params![id, state, error, iso8601_utc_now()],
        );
    }
}

/// Everything in the source root except Naurix's own bookkeeping files (marker, lock, probes).
fn source_entries(src: &Path) -> Result<Vec<Entry>, StorageError> {
    let all = walk(src).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidInput {
            StorageError::Refused(format!(
                "The knowledge folder contains a symbolic link ({e}). Links are never followed or copied; remove it and try again."
            ))
        } else {
            io(e)
        }
    })?;
    Ok(all
        .into_iter()
        .filter(|e| {
            let top = e.rel.components().count() == 1;
            let name = e.rel.to_string_lossy();
            !(top && (name == MARKER || name == LOCK || name.starts_with(".naurix-probe-")))
        })
        .collect())
}

fn top_level(entries: &[Entry]) -> impl Iterator<Item = &Entry> {
    entries.iter().filter(|e| e.rel.components().count() == 1)
}

/// Undo a partial placement in the destination after a failure.
fn remove_placed(dest: &Path, entries: &[Entry]) {
    for e in top_level(entries) {
        let p = dest.join(&e.rel);
        let _ = if e.is_dir {
            std::fs::remove_dir_all(&p)
        } else {
            std::fs::remove_file(&p)
        };
    }
    let _ = std::fs::remove_file(dest.join(MARKER));
}

fn canonical(p: &Path) -> Result<PathBuf, StorageError> {
    std::fs::canonicalize(p)
        .map_err(|_| StorageError::Refused(format!("The folder {} cannot be opened.", p.display())))
}

/// A warning when the folder looks like one a cloud client synchronises. Recognised by its path only.
fn synced_folder_warning(p: &Path) -> Option<String> {
    let s = p.to_string_lossy();
    const MARKS: [&str; 6] = [
        "/Library/Mobile Documents/",
        "/Library/CloudStorage/",
        "/Dropbox",
        "/OneDrive",
        "/Google Drive",
        "/iCloud Drive",
    ];
    MARKS.iter().any(|m| s.contains(m)).then(|| {
        "This folder looks like it is synchronised by a cloud service, which would copy your knowledge off this computer.".to_string()
    })
}
