//! Navegação pela árvore (explorar pastas).

use serde::Serialize;
use tauri::State;

use super::{no_scan, AppState};
use crate::analysis;
use crate::scan::flags;

#[derive(Serialize)]
pub struct Item {
    id: u32,
    name: String,
    size: u64,
    files: u32,
    modified: i64,
    is_dir: bool,
    category: &'static str,
    cloud: bool,
    link: bool,
    denied: bool,
}

#[derive(Serialize)]
pub struct Crumb {
    id: u32,
    name: String,
}

#[derive(Serialize)]
pub struct Children {
    id: u32,
    path: String,
    size: u64,
    files: u32,
    crumbs: Vec<Crumb>,
    items: Vec<Item>,
    /// Itens que ficaram de fora do limite (somados).
    rest_count: usize,
    rest_size: u64,
}

#[tauri::command]
pub fn children(state: State<'_, AppState>, id: u32, limit: Option<usize>) -> Result<Children, String> {
    let guard = state.tree.read().unwrap();
    let t = guard.as_ref().ok_or_else(no_scan)?;
    let id = if t.is_alive(id) { id } else { 0 };
    let node = &t.nodes[id as usize];
    let limit = limit.unwrap_or(300);
    let items: Vec<Item> = node
        .children
        .iter()
        .take(limit)
        .map(|&c| {
            let n = &t.nodes[c as usize];
            Item {
                id: c,
                name: n.name.to_string(),
                size: n.size,
                files: n.files,
                modified: n.modified,
                is_dir: n.is_dir(),
                category: if n.is_dir() { "folder" } else { analysis::category(&n.name) },
                cloud: n.has(flags::CLOUD_ONLY),
                link: n.has(flags::LINK),
                denied: n.has(flags::DENIED),
            }
        })
        .collect();
    let rest: Vec<u32> = node.children.iter().skip(limit).copied().collect();
    let crumbs = t
        .ancestry(id)
        .into_iter()
        .map(|a| Crumb {
            id: a,
            name: if a == 0 { t.root_path.to_string_lossy().into_owned() } else { t.nodes[a as usize].name.to_string() },
        })
        .collect();
    Ok(Children {
        id,
        path: t.path_of(id).to_string_lossy().into_owned(),
        size: node.size,
        files: node.files,
        crumbs,
        items,
        rest_count: rest.len(),
        rest_size: rest.iter().map(|&c| t.nodes[c as usize].size).sum(),
    })
}
