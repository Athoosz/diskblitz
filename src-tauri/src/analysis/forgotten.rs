//! Arquivos e pastas esquecidos (sem modificação há muito tempo).

use serde::Serialize;

use super::{category, now_secs, DAY};
use crate::scan::{flags, Tree};

#[derive(Debug, Clone, Serialize)]
pub struct Forgotten {
    pub id: u32,
    pub path: String,
    pub name: String,
    pub size: u64,
    pub files: u32,
    pub modified: i64,
    pub is_dir: bool,
    pub category: &'static str,
}

/// Arquivos e PASTAS INTEIRAS sem nenhuma modificação há `days` dias.
/// Uma pasta qualifica se for grande (>= 4× o mínimo) e nada dentro mudar no período;
/// nesse caso não listamos os arquivos dela separadamente.
pub fn find_forgotten(tree: &Tree, days: u32, min_size: u64, limit: usize) -> Vec<Forgotten> {
    let cutoff = now_secs() - days as i64 * DAY;
    let mut out = Vec::new();
    let mut stack = vec![0u32];
    while let Some(id) = stack.pop() {
        for &c in &tree.nodes[id as usize].children {
            let n = &tree.nodes[c as usize];
            if n.has(flags::REMOVED) || n.has(flags::LINK) || n.size < min_size {
                continue;
            }
            let old = n.modified > 0 && n.modified < cutoff;
            if n.is_dir() {
                if old && n.size >= min_size.saturating_mul(4) {
                    out.push(item(tree, c, "folder"));
                } else {
                    stack.push(c);
                }
            } else if old {
                out.push(item(tree, c, category(&n.name)));
            }
        }
    }
    out.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    out.truncate(limit);
    out
}

pub(super) fn item(tree: &Tree, id: u32, cat: &'static str) -> Forgotten {
    let n = &tree.nodes[id as usize];
    Forgotten {
        id,
        path: tree.path_of(id).to_string_lossy().into_owned(),
        name: n.name.to_string(),
        size: n.size,
        files: n.files,
        modified: n.modified,
        is_dir: n.is_dir(),
        category: cat,
    }
}
