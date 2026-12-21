# ADR 0034 — Knowledge storage foundation (M1)
**Status:** Accepted (2026-12-21, maintainer). Implemented; see the implementation log at the end. Follows the architecture audit of 2026-12-21. Covers only the storage foundation; no knowledge content is stored by this ADR.

## Context
A Knowledge System is planned (workspace and global knowledge, later a retrieval provider such as LightRAG, portable export, Git sync). Before any of that, Naurix needs a place to keep knowledge files that the user controls, including on an external drive.

Facts from the code (2026-12-21):
- The data folder is `app_data_dir()`, i.e. `<data dir>/dev.naurix.app` (`src-tauri/src/lib.rs` `init`), overridable by `NAURIX_DATA_DIR`. It holds `naurix.db` and the operational folders `skills/`, `worktrees/`, `signals/`, `mcp-backups/`.
- Absolute paths into that folder are recorded elsewhere: `worktrees.path` (and Git's own `.git/worktrees` in the user's repository), skill symlinks in agent folders pointing at `skills/<id>/current`, and `mcp_sync_runs.backup_path`. Moving the whole data folder would break all three.
- `init` calls `create_dir_all` on the data folder unconditionally. Applied to a configured path on an unplugged drive, this would create an empty folder in its place (assumed from POSIX behaviour, to be confirmed by a test).
- Workspace ids come from `persistence::new_id()`: stable and independent of the path, already the foreign key of every workspace-owned table. They are not UUIDs.
- `write_atomic` exists but is private to `mcp/sync.rs`; `platform::create_private_dir` / `create_private_file` exist; `sha2` is already a dependency. There is no free-space check, no file lock and no logging framework.

## Decision

### 1. Only the knowledge root moves
- The application home stays `app_data_dir()` (`dev.naurix.app`); it is **not** renamed to `Naurix`. The database and the operational folders stay there and are never migrated by this feature.
- A separate **knowledge root** holds knowledge files. Its default is `<app home>/knowledge`. The user may choose another folder, including one on an external drive.
- The chosen path is stored under its own settings key, `storage.root` (absent or `null` = default), not inside `app.settings`, so the general settings command cannot change it. The folder is always chosen through a dialog the backend opens; the webview never sends a path (pattern of ADR 0031 §7).

### 2. Identity and availability of a root
- A root contains a marker `.naurix-storage.json`: `{ "format": 1, "rootId": "<id>", "createdAt": "<iso>" }`.
- The **default** root is created on first use. A **configured** root is **never created automatically**: if the folder is missing, unreadable, read-only or has a marker with another `rootId`, its state is `Unavailable`, `ReadOnly` or `NotNaurix`, and knowledge features say so. Terminals, agents and every other feature keep working (terminal-first).
- States: `Ready`, `Uninitialized` (default root not yet created), `Unavailable`, `ReadOnly`, `NotNaurix`, `Migrating`.

### 3. Layout (M1)
```
<knowledge root>/
├── .naurix-storage.json
├── .lock
├── workspaces/<workspace-id>/
│   ├── manifest.json        { format, workspaceId, name, createdAt } — no absolute path
│   └── knowledge/           (empty in M1)
└── global/knowledge/        (empty in M1)
```
Folders are created lazily and private to the user (`platform::create_private_dir`). Deferred: `runtime/<provider>/` (disposable provider data such as an index), `cache/`, `logs/`, `backups/`, `config/`.

### 4. Workspace identity
- The existing workspace id is the identity; it is not rewritten. Knowledge folders are named by it.
- **Relink**: a workspace whose folder moved can be pointed at the new folder, keeping its id (and so its sessions history, memory, workflows and knowledge). The new folder is validated like a new workspace and must not already belong to another workspace.
- Removing a workspace keeps its knowledge folder in M1 (it holds no content yet); a purge rule comes with the first content.
- A globally unique `portableId` for export is deferred to the portable-knowledge ADR.

### 5. Migrating the root
1. **Preflight**: absolute path; not inside the current root and not containing it; not inside a Git repository (`memory::inside_git_repo`) or a workspace folder; a write probe succeeds; the folder is empty (a `.DS_Store` is ignored); free space at least 110 % of the source size where the platform can tell; no symbolic links in the source.
2. A journal row (`storage_migrations`, migration 9) is written **before** any file is touched.
3. Knowledge writes are frozen (one in-process lock); `.lock`, created exclusively in the source root for the duration of the move, refuses a second move, including one from another Naurix instance.
4. Files are copied into `dest/.naurix-incoming-<id>/`, flushed, and verified by SHA-256 against the source.
5. The incoming folder's contents are renamed into place (same volume); the marker is written last.
6. One SQLite transaction sets `storage.root` (or removes it when the destination is the default folder) and marks the journal `done`.
7. **The old root is never deleted automatically**; the UI shows where it is so the user can remove it when sure.

At startup `recover()` removes the `.naurix-incoming-<id>` folder and the source `.lock` of any unfinished row and marks it `failed` with `interrupted`. Because the setting and the journal change in one transaction, an unfinished row never has a switched setting: the old root is still in use. Any IO error during copy (including an unplugged drive) aborts, cleans up best effort and leaves the setting unchanged. Rollback is setting the old root back, which is intact.

### 6. Placement in the code
- Core: `crates/core/src/storage/` (`StorageManager`, resolution, validation, migration, recovery) and shared file helpers (`write_atomic` moved out of `mcp/sync.rs`, verified copy). `platform::free_space` (unix via `statvfs`; `None` elsewhere until validated).
- Tauri: `src-tauri/src/storage.rs`, thin commands; it opens the folder dialog itself and reports migration progress over a `Channel`.
- UI: a Storage section in Settings showing the path and state, choose/migrate with progress, reset to default, forget the old root.

## Out of scope
Storing any knowledge content, importing or scanning repositories, indexing, LightRAG, PostgreSQL, embeddings, an MCP gateway, Git sync, remote storage. Storing knowledge content needs its own ADR because it is an exception to DATA-003 and to ADR 0031 (memory is user-typed only); that ADR also decides whether memory notes become workspace knowledge.

## Consequences
- Migration 9 adds `storage_migrations` (paths, state, counts, a fixed-vocabulary error; no content).
- Tests use temporary folders, `Db::open_in_memory` and injected faults (failing after N files, no free space, read-only folder); no real user data.
- Risks: an exFAT/FAT drive ignores Unix permissions (warned at validation); a folder synced by a cloud client would copy knowledge off the machine (warned where the path is recognisable); Windows and Linux paths and free-space checks are unvalidated (ADR 0021).

## Implementation log (2026-12-21)
Branch `feat/storage-foundation`. Core: `crates/core/src/storage/{mod.rs,migrate.rs}`, `crates/core/src/fsutil.rs` (`write_atomic` moved here from `mcp/sync.rs`, plus `sha256_file` and a `walk` that refuses symbolic links), `platform::free_space`, migration 9, `Db::relink_workspace`. Tauri: `src-tauri/src/storage.rs` (`storage_status`, `storage_move`, `storage_use_default`), `workspace_relink`, and `StorageManager::recover()` in `init`. UI: Settings, Storage (`src/features/storage/`) and a "locate folder" button on unavailable workspaces. No new dependency.

Decided while implementing:
- **Use the default folder** moves the contents back when the custom root is usable (the default folder must be empty: a folder left behind by an earlier move is refused with its path), and only clears the setting when the custom root is unavailable, leaving those files alone.
- Moving into the default folder removes the `storage.root` setting instead of recording the default path.
- The journal goes from `copying` straight to `done` or `failed`; there is no separate `switched` state because the switch and the journal update are one transaction.
- The cloud-folder warning is recognised by path only (iCloud `Mobile Documents`, `CloudStorage`, Dropbox, OneDrive, Google Drive) and asks for a second confirmation; it does not block.
- Relink takes the folder from the existing frontend folder picker, like `workspace_create`; only the storage move has the backend open its own dialog.

Verified: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (new: 12 storage integration tests, 4 `fsutil`, 1 `platform`, 1 relink, schema guard extended), `pnpm typecheck`, `pnpm test` (2 new).

**Not verified (needs a person on macOS):** the folder dialog and warning dialog in the running app; moving to a real external drive (APFS and exFAT), unplugging it while Naurix runs and at startup; that `create_dir_all` on an unmounted `/Volumes/...` path would indeed create a folder on the boot disk (the code never calls it for a configured root, so this only matters as the reason for the rule); case-insensitive path handling of `canonicalize` on APFS; Linux and Windows (`free_space` is `None` there).
