//! Tauri commands for the knowledge storage root (ADR 0034). The webview never names a folder: moving
//! the root opens the OS folder dialog from here, validates the choice in Core, asks again when there
//! is a warning, and reports progress over a channel.

use naurix_core::storage::{MigrationResult, Progress, RootStatus, StorageManager};
use serde::Serialize;
use std::sync::Arc;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

pub type SharedStorage = Arc<StorageManager>;

fn err(e: impl ToString) -> String {
    e.to_string()
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MoveOutcome {
    /// The user closed a dialog. Nothing changed.
    Cancelled,
    /// Already using that root; nothing to do.
    Unchanged,
    /// The setting changed without copying (the previous root was not available).
    Switched,
    Moved {
        #[serde(flatten)]
        result: MigrationResult,
    },
}

#[tauri::command]
pub async fn storage_status(storage: State<'_, SharedStorage>) -> Result<RootStatus, String> {
    storage.status().map_err(err)
}

/// Pick a folder and move the knowledge root into it.
#[tauri::command]
pub async fn storage_move(
    app: AppHandle,
    storage: State<'_, SharedStorage>,
    on_progress: Channel<Progress>,
) -> Result<MoveOutcome, String> {
    let sm = storage.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(dest) = app
            .dialog()
            .file()
            .set_title("Choose an empty folder for Naurix knowledge")
            .blocking_pick_folder()
            .and_then(|p| p.into_path().ok())
        else {
            return Ok(MoveOutcome::Cancelled);
        };
        let v = sm.validate_destination(&dest).map_err(err)?;
        if !v.warnings.is_empty() {
            let ok = app
                .dialog()
                .message(format!(
                    "{}\n\nMove the knowledge folder here anyway?",
                    v.warnings.join("\n")
                ))
                .title("Move knowledge here?")
                .kind(MessageDialogKind::Warning)
                .buttons(MessageDialogButtons::OkCancelCustom(
                    "Move here".into(),
                    "Cancel".into(),
                ))
                .blocking_show();
            if !ok {
                return Ok(MoveOutcome::Cancelled);
            }
        }
        let result = sm
            .migrate(&dest, &mut |p| {
                let _ = on_progress.send(p);
            })
            .map_err(err)?;
        Ok(MoveOutcome::Moved { result })
    })
    .await
    .map_err(err)?
}

/// Return to the default folder: move back if the current root is usable, otherwise only forget it.
#[tauri::command]
pub async fn storage_use_default(
    storage: State<'_, SharedStorage>,
    on_progress: Channel<Progress>,
) -> Result<MoveOutcome, String> {
    let sm = storage.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if sm.status().map_err(err)?.is_default {
            return Ok(MoveOutcome::Unchanged);
        }
        Ok(
            match sm
                .use_default(&mut |p| {
                    let _ = on_progress.send(p);
                })
                .map_err(err)?
            {
                Some(result) => MoveOutcome::Moved { result },
                None => MoveOutcome::Switched,
            },
        )
    })
    .await
    .map_err(err)?
}
