//! Knowledge storage root (ADR 0034). Naurix keeps its database and operational folders in the app
//! home, which never moves. Knowledge files live under a separate *knowledge root*: by default
//! `<app home>/knowledge`, or a folder the user chose (for example on an external drive).
//!
//! Rules: a configured root is never created automatically (an unplugged drive must not turn into an
//! empty folder on the boot disk); a root is identified by a marker file; moving the root copies,
//! verifies and then switches, and never deletes the old folder. No knowledge content exists yet.

mod migrate;

pub use migrate::{MigrationResult, Progress, Validation};

use crate::fsutil::write_atomic;
use crate::persistence::{iso8601_utc_now, new_id, Db, DbError};
use crate::platform::create_private_dir;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Settings key holding `{ "path": "<absolute>", "rootId": "<id>" }`; absent means the default root.
pub const SETTING_KEY: &str = "storage.root";
/// Marker file that identifies a knowledge root.
pub const MARKER: &str = ".naurix-storage.json";
/// Present in a root while it is being moved; guards against a second move (also from another instance).
pub const LOCK: &str = ".lock";
const FORMAT: u64 = 1;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    /// The root cannot be used right now (missing drive, read-only, not a Naurix folder, moving).
    #[error("{0}")]
    Unavailable(String),
    /// The request was refused before anything was changed.
    #[error("{0}")]
    Refused(String),
    #[error("{0}")]
    Io(String),
    #[error(transparent)]
    Db(#[from] DbError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RootState {
    /// Exists, carries the expected marker and is writable.
    Ready,
    /// The default root has not been created yet; it is created on first use.
    Uninitialized,
    /// The configured folder is missing or is not a folder (for example an unplugged drive).
    Unavailable,
    /// The folder exists but Naurix cannot write to it.
    ReadOnly,
    /// The folder has no marker, or a marker of another root.
    NotNaurix,
    /// A move is in progress.
    Migrating,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RootStatus {
    pub path: String,
    pub state: RootState,
    pub is_default: bool,
    pub root_id: Option<String>,
    /// Free bytes on the root's volume, where the platform can tell.
    pub free_bytes: Option<u64>,
}

pub struct StorageManager {
    db: Arc<Db>,
    app_home: PathBuf,
    /// Held by anything that writes into the root, and by a move for its whole duration.
    write: Mutex<()>,
    migrating: AtomicBool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Configured {
    path: PathBuf,
    root_id: String,
}

impl StorageManager {
    pub fn new(db: Arc<Db>, app_home: PathBuf) -> Self {
        Self {
            db,
            app_home,
            write: Mutex::new(()),
            migrating: AtomicBool::new(false),
        }
    }

    pub fn default_root(&self) -> PathBuf {
        self.app_home.join("knowledge")
    }

    fn configured(&self) -> Result<Option<Configured>, StorageError> {
        let Some(raw) = self.db.get_setting(SETTING_KEY)? else {
            return Ok(None);
        };
        let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
        match (v["path"].as_str(), v["rootId"].as_str()) {
            (Some(p), Some(id)) if Path::new(p).is_absolute() => Ok(Some(Configured {
                path: PathBuf::from(p),
                root_id: id.to_string(),
            })),
            _ => Ok(None),
        }
    }

    fn set_configured(&self, c: Option<&Configured>) -> Result<(), StorageError> {
        match c {
            Some(c) => self.db.set_setting(
                SETTING_KEY,
                &json!({ "path": c.path.to_string_lossy(), "rootId": c.root_id }).to_string(),
            )?,
            None => self.db.delete_setting(SETTING_KEY)?,
        }
        Ok(())
    }

    /// The root in use and whether it is the default one.
    pub fn current(&self) -> Result<(PathBuf, bool), StorageError> {
        Ok(match self.configured()? {
            Some(c) => (c.path, false),
            None => (self.default_root(), true),
        })
    }

    /// Inspect the root without creating or changing anything except a short-lived write probe.
    pub fn status(&self) -> Result<RootStatus, StorageError> {
        let (path, is_default) = self.current()?;
        let expected = self.configured()?.map(|c| c.root_id);
        let (state, root_id) = if self.migrating.load(Ordering::SeqCst) {
            (RootState::Migrating, read_marker(&path))
        } else {
            inspect(&path, is_default, expected.as_deref())
        };
        Ok(RootStatus {
            free_bytes: path
                .is_dir()
                .then(|| crate::platform::free_space(&path))
                .flatten(),
            path: path.to_string_lossy().into_owned(),
            state,
            is_default,
            root_id,
        })
    }

    /// The root, ready for use. Creates the default root on first use; never creates a configured one.
    pub fn root(&self) -> Result<PathBuf, StorageError> {
        if self.migrating.load(Ordering::SeqCst) {
            return Err(StorageError::Unavailable(
                "The knowledge folder is being moved. Try again when the move has finished.".into(),
            ));
        }
        let (path, is_default) = self.current()?;
        let expected = self.configured()?.map(|c| c.root_id);
        match inspect(&path, is_default, expected.as_deref()).0 {
            RootState::Ready => Ok(path),
            RootState::Uninitialized => {
                create_private_dir(&path).map_err(io)?;
                write_marker(&path, &new_id())?;
                Ok(path)
            }
            state => Err(StorageError::Unavailable(unavailable_message(state, &path))),
        }
    }

    /// The knowledge folder of a workspace, created on first use with a manifest. The manifest holds no
    /// absolute path, so the folder stays portable.
    pub fn workspace_dir(&self, workspace_id: &str) -> Result<PathBuf, StorageError> {
        let w = self.db.workspace(workspace_id)?;
        if w.id.is_empty() || !w.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(StorageError::Refused("Unusable workspace id.".into()));
        }
        let _g = self.write.lock().unwrap();
        let dir = self.root()?.join("workspaces").join(&w.id);
        create_private_dir(&dir.join("knowledge")).map_err(io)?;
        let manifest = dir.join("manifest.json");
        if !manifest.exists() {
            let body = json!({
                "format": FORMAT,
                "workspaceId": w.id,
                "name": w.name,
                "createdAt": iso8601_utc_now(),
            });
            write_atomic(&manifest, pretty(&body).as_bytes(), None).map_err(io)?;
        }
        Ok(dir)
    }

    /// The folder for knowledge shared across workspaces, created on first use.
    pub fn global_dir(&self) -> Result<PathBuf, StorageError> {
        let _g = self.write.lock().unwrap();
        let dir = self.root()?.join("global").join("knowledge");
        create_private_dir(&dir).map_err(io)?;
        Ok(dir)
    }

    pub(crate) fn db(&self) -> &Db {
        &self.db
    }
}

/// State of `path` as a root. `expected` is the root id recorded in the setting (none for the default).
fn inspect(path: &Path, is_default: bool, expected: Option<&str>) -> (RootState, Option<String>) {
    if !path.exists() {
        let s = if is_default {
            RootState::Uninitialized
        } else {
            RootState::Unavailable
        };
        return (s, None);
    }
    if !path.is_dir() {
        return (RootState::Unavailable, None);
    }
    let id = read_marker(path);
    let state = match (&id, expected) {
        (None, _) if is_default => RootState::Uninitialized,
        (None, _) => RootState::NotNaurix,
        (Some(id), Some(exp)) if id != exp => RootState::NotNaurix,
        _ if !writable(path) => RootState::ReadOnly,
        _ => RootState::Ready,
    };
    (state, id)
}

pub(crate) fn read_marker(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join(MARKER)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v["rootId"].as_str().map(str::to_string)
}

pub(crate) fn write_marker(root: &Path, root_id: &str) -> Result<(), StorageError> {
    let body = json!({ "format": FORMAT, "rootId": root_id, "createdAt": iso8601_utc_now() });
    write_atomic(&root.join(MARKER), pretty(&body).as_bytes(), None).map_err(io)
}

pub(crate) fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".naurix-probe-{}", new_id()));
    let ok = crate::platform::create_private_file(&probe).is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default() + "\n"
}

pub(crate) fn io(e: std::io::Error) -> StorageError {
    StorageError::Io(format!("File error: {e}"))
}

fn unavailable_message(state: RootState, path: &Path) -> String {
    let p = path.display();
    match state {
        RootState::Unavailable => format!("The knowledge folder {p} is not available. If it is on an external drive, connect the drive, or choose another folder in Settings, Storage."),
        RootState::ReadOnly => format!("Naurix cannot write to the knowledge folder {p}. Check its permissions, or choose another folder in Settings, Storage."),
        RootState::NotNaurix => format!("The folder {p} is not the knowledge folder Naurix expects (its marker is missing or belongs to another folder). Choose the right folder in Settings, Storage."),
        _ => format!("The knowledge folder {p} cannot be used right now."),
    }
}
