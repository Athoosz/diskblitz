//! Discos e atalhos da tela inicial.

use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Serialize)]
pub struct Drive {
    path: String,
    total: u64,
    free: u64,
}

#[derive(Serialize)]
pub struct Place {
    label: &'static str,
    path: String,
}

#[derive(Serialize)]
pub struct Places {
    drives: Vec<Drive>,
    places: Vec<Place>,
}

#[tauri::command]
pub fn places() -> Places {
    let mut drives = Vec::new();
    for letter in b'A'..=b'Z' {
        let path = format!("{}:\\", letter as char);
        if Path::new(&path).is_dir() {
            let total = fs2::total_space(&path).unwrap_or(0);
            let free = fs2::available_space(&path).unwrap_or(0);
            if total > 0 {
                drives.push(Drive { path, total, free });
            }
        }
    }
    let mut places = Vec::new();
    let mut add = |label, p: Option<PathBuf>| {
        if let Some(p) = p.filter(|p| p.is_dir()) {
            places.push(Place { label, path: p.to_string_lossy().into_owned() });
        }
    };
    add("Minha pasta de usuário", dirs::home_dir());
    add("Downloads", dirs::download_dir());
    add("Documentos", dirs::document_dir());
    add("Área de trabalho", dirs::desktop_dir());
    add("Vídeos", dirs::video_dir());
    Places { drives, places }
}
