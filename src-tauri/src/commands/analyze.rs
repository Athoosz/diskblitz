//! Análises: visão geral, lixo conhecido, esquecidos e duplicatas.

use std::sync::atomic::Ordering;

use tauri::{AppHandle, Emitter, State};

use super::{no_scan, AppState, BusyGuard};
use crate::analysis::{self, Forgotten, JunkHit, Overview};
use crate::dupes::{self, DupGroup};

#[tauri::command]
pub fn overview(state: State<'_, AppState>) -> Result<Overview, String> {
    let guard = state.tree.read().unwrap();
    Ok(analysis::overview(guard.as_ref().ok_or_else(no_scan)?, 100))
}

#[tauri::command]
pub fn largest(
    state: State<'_, AppState>,
    category: Option<String>,
    query: String,
    days: u32,
) -> Result<Vec<Forgotten>, String> {
    let guard = state.tree.read().unwrap();
    let t = guard.as_ref().ok_or_else(no_scan)?;
    let filter = analysis::Filter { category: category.as_deref(), query: &query, min_age_days: days };
    Ok(analysis::largest(t, filter, 100))
}

#[tauri::command]
pub fn junk(state: State<'_, AppState>) -> Result<Vec<JunkHit>, String> {
    let guard = state.tree.read().unwrap();
    Ok(analysis::find_junk(guard.as_ref().ok_or_else(no_scan)?))
}

#[tauri::command]
pub fn forgotten(state: State<'_, AppState>, days: u32, min_mb: u64) -> Result<Vec<Forgotten>, String> {
    let guard = state.tree.read().unwrap();
    let t = guard.as_ref().ok_or_else(no_scan)?;
    Ok(analysis::find_forgotten(t, days, min_mb * 1024 * 1024, 500))
}

#[tauri::command]
pub async fn duplicates(app: AppHandle, state: State<'_, AppState>, min_mb: u64) -> Result<Vec<DupGroup>, String> {
    let _busy = BusyGuard::take(&state.busy)?;
    state.cancel.store(false, Ordering::SeqCst);
    let cands = {
        let guard = state.tree.read().unwrap();
        dupes::candidates(guard.as_ref().ok_or_else(no_scan)?, min_mb.max(1) * 1024 * 1024)
    };
    let cancel = state.cancel.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let emit = |p: dupes::DupProgress| {
            let _ = app.emit("dupes-progress", p);
        };
        let mut groups = dupes::find(cands, &cancel, &emit)?;
        groups.truncate(1000);
        Ok::<Vec<DupGroup>, String>(groups)
    })
    .await
    .map_err(|e| e.to_string())?
}
