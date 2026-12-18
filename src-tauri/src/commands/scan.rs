//! Varredura do disco e cancelamento.

use std::path::Path;
use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use super::{AppState, BusyGuard};
use crate::scan::{self, Tree};

#[derive(Serialize)]
pub struct Summary {
    root: String,
    size: u64,
    files: u32,
    dirs: u64,
    errors: u64,
    elapsed_ms: u64,
    drive_total: u64,
    drive_free: u64,
}

fn summary(t: &Tree) -> Summary {
    Summary {
        root: t.root_path.to_string_lossy().into_owned(),
        size: t.root().size,
        files: t.root().files,
        dirs: t.dirs,
        errors: t.errors,
        elapsed_ms: t.elapsed_ms,
        drive_total: fs2::total_space(&t.root_path).unwrap_or(0),
        drive_free: fs2::available_space(&t.root_path).unwrap_or(0),
    }
}

#[tauri::command]
pub async fn scan(app: AppHandle, state: State<'_, AppState>, path: String) -> Result<Summary, String> {
    let _busy = BusyGuard::take(&state.busy)?;
    state.cancel.store(false, Ordering::SeqCst);
    let cancel = state.cancel.clone();
    let emitter = app.clone();
    let tree = tauri::async_runtime::spawn_blocking(move || {
        scan::scan(Path::new(&path), cancel, |p| {
            let _ = emitter.emit("scan-progress", p);
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    let s = summary(&tree);
    *state.tree.write().unwrap() = Some(tree);
    Ok(s)
}

#[tauri::command]
pub fn cancel(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}
