//! Histórico do que já foi liberado.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::history::{self, Summary};

/// Arquivo do histórico, na pasta de dados do app.
pub(crate) fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("history.json"))
}

/// Total já liberado e quantas limpezas foram feitas.
#[tauri::command]
pub fn history(app: AppHandle) -> Summary {
    let entries = file(&app).map(|f| history::load(&f)).unwrap_or_default();
    history::summarize(&entries)
}
