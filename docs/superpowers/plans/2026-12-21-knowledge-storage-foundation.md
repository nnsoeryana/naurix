# Knowledge Storage Foundation (M1) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A knowledge root that the user can relocate safely (including to an external drive), with per-workspace and global folders, plus workspace relink.

**Architecture:** A `storage` module in Core owns root resolution, validation, folder creation, migration and recovery; the database and operational folders never move. Tauri adds thin commands that open the folder dialog themselves; the UI adds a Storage section in Settings and a relink action for unavailable workspaces.

**Tech Stack:** Rust (rusqlite, sha2, serde_json, libc in `platform.rs` only), Tauri 2 + dialog plugin, React 19.

**Spec:** `docs/adr/0034-knowledge-storage-foundation.md`

## Global Constraints
- App home stays `app_data_dir()` (`dev.naurix.app`); only the knowledge root is configurable. Default root: `<app home>/knowledge`.
- Setting key `storage.root` (JSON string or absent), separate from `app.settings`.
- A configured root is never created automatically. Marker `.naurix-storage.json` = `{ "format": 1, "rootId", "createdAt" }`.
- No new dependency. Unix-only APIs only in `crates/core/src/platform.rs`.
- The webview never sends a path; the backend opens the dialog.
- Old root never deleted automatically. No knowledge content is stored.

## Review Focus
- Configured root on an unplugged drive at startup → `Unavailable`, no folder created, app starts, terminals work.
- Destination inside the current root (or vice versa) or inside a Git repo → refused before any file is touched.
- Copy fails midway → old root still active, setting unchanged, no `.naurix-incoming-*` left after `recover()`.
- Symlink inside the source root → refused.
- Relink to a folder that already belongs to another workspace → refused, id unchanged.

---

### Task 1: Shared file helpers and free space
**Files:** Create `crates/core/src/fsutil.rs`; modify `crates/core/src/mcp/sync.rs` (use `fsutil::write_atomic`), `crates/core/src/platform.rs` (`free_space`), `crates/core/src/lib.rs`.
**Produces:** `fsutil::write_atomic(path:&Path, bytes:&[u8], like:Option<&Path>) -> io::Result<()>`; `fsutil::sha256_file(&Path) -> io::Result<String>`; `fsutil::walk(root:&Path) -> io::Result<Vec<Entry>>` (relative path, is_dir, len; `Err(InvalidInput)` on a symlink); `platform::free_space(&Path) -> Option<u64>`.
- [ ] Tests (in `fsutil.rs`): atomic write leaves no tmp file and replaces content; walk lists nested files, refuses a symlink (unix); free_space of temp dir > 0 on unix.
- [ ] Implement; MCP tests still green (`cargo test -p naurix-core --test mcp`).

### Task 2: Migration 9
**Files:** `crates/core/src/persistence/mod.rs`, `persistence/tests.rs`.
- [ ] Append `storage_migrations(id, source, destination, state, files_total, bytes_total, error, started_at, finished_at)`.
- [ ] Extend the content-free schema test to cover the new table.

### Task 3: Root resolution
**Files:** Create `crates/core/src/storage/mod.rs`, `crates/core/tests/storage.rs`.
**Produces:** `StorageManager::new(db:Arc<Db>, app_home:PathBuf)`; `status() -> RootStatus { path, state: RootState, is_default, root_id }`; `root() -> Result<PathBuf, StorageError>` (creates default lazily, never a configured one); `workspace_dir(id) / global_dir()` (create lazily, private, manifest for workspace); `validate_destination(&Path) -> Result<Validation, StorageError>`.
- [ ] Tests: default created on first `root()`; configured missing → `Unavailable` and nothing created; foreign marker → `NotNaurix`; read-only (unix) → `ReadOnly`; workspace manifest has no absolute path; unknown workspace id refused.

### Task 4: Migration and recovery
**Files:** `crates/core/src/storage/migrate.rs`, `tests/storage.rs`.
**Produces:** `StorageManager::migrate(dest:&Path, progress:&mut dyn FnMut(Progress)) -> Result<MigrationResult, StorageError>`; `recover() -> usize`; `reset_default()`; `forget_old_root(path)` is out (user deletes in Finder; we only show the path).
- [ ] Tests: success switches setting, old root intact, marker same rootId; dest inside source / source inside dest / in Git repo / non-empty foreign folder refused; injected failure after N files → setting unchanged, journal `failed`, incoming removed; recover cleans a `copying` row.

### Task 5: Workspace relink
**Files:** `crates/core/src/persistence/mod.rs` (`relink_workspace(id, root) -> Result<Workspace, DbError>`), `persistence/tests.rs`.
- [ ] Tests: id kept, path updated; folder used by another workspace refused; missing folder refused.

### Task 6: Tauri wiring
**Files:** Create `src-tauri/src/storage.rs`; modify `src-tauri/src/lib.rs`, `src-tauri/src/workspace.rs` (`workspace_relink` opens folder dialog).
- [ ] `init` builds `StorageManager`, calls `recover()`, `manage`s it. Commands `storage_status`, `storage_choose_and_migrate` (dialog + progress `Channel`), `storage_reset_default`, `workspace_relink`.
- [ ] `cargo clippy --workspace -- -D warnings` clean.

### Task 7: UI
**Files:** Create `src/features/storage/{api.ts,StorageSettings.tsx,api.test.ts}`; modify `src/features/settings/SettingsView.tsx`, workspace sidebar for relink.
- [ ] Storage section: path, state with actionable text, Move…, progress, Use default. Relink button on unavailable workspaces.
- [ ] `pnpm typecheck && pnpm test`.

### Task 8: Docs
- [ ] ADR index row, PRD requirements, TECHNICAL_DESIGN storage section, USER_MANUAL Storage section, ADR implementation log.
