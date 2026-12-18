//! Percurso paralelo de pastas (`read_dir` + rayon) que devolve nós "crus".

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use rayon::prelude::*;

use super::tree::flags;
use super::Progress;

#[cfg(windows)]
mod attr {
    pub const OFFLINE: u32 = 0x1000;
    pub const RECALL_ON_OPEN: u32 = 0x40000;
    pub const RECALL_ON_DATA_ACCESS: u32 = 0x400000;
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Meta {
    size: u64,
    modified: i64,
    flags: u8,
}

fn read_meta(md: &std::fs::Metadata, is_dir: bool) -> Meta {
    let mut f = if is_dir { flags::DIR } else { 0 };
    let modified = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let mut size = if is_dir { 0 } else { md.len() };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        let a = md.file_attributes();
        if !is_dir && a & (attr::OFFLINE | attr::RECALL_ON_OPEN | attr::RECALL_ON_DATA_ACCESS) != 0 {
            f |= flags::CLOUD_ONLY;
            size = 0;
        }
    }
    Meta {
        size,
        // A data de uma pasta é calculada depois (a mais recente de dentro).
        modified: if is_dir { 0 } else { modified },
        flags: f,
    }
}

/// Nó "cru" devolvido pela varredura paralela; vira `Node` na etapa de achatamento.
pub(super) struct Raw {
    pub(super) name: Box<str>,
    pub(super) size: u64,
    pub(super) modified: i64,
    pub(super) flags: u8,
    pub(super) kids: Vec<Raw>,
}

/// Estado compartilhado entre as threads de trabalho (só contadores e o "estou em...").
pub(super) struct Ctx {
    pub(super) cancel: Arc<AtomicBool>,
    pub(super) files: AtomicU64,
    pub(super) dirs: AtomicU64,
    pub(super) bytes: AtomicU64,
    pub(super) denied: AtomicU64,
    pub(super) current: Mutex<String>,
}

impl Ctx {
    pub(super) fn snapshot(&self, estimated: u64) -> Progress {
        Progress {
            files: self.files.load(Ordering::Relaxed),
            dirs: self.dirs.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            denied: self.denied.load(Ordering::Relaxed),
            estimated,
            current: self.current.lock().map(|c| c.clone()).unwrap_or_default(),
        }
    }
}

/// `None` = a pasta não pôde ser lida (sem permissão etc.); o pai a marca com 🔒.
pub(super) fn walk(dir: &Path, ctx: &Ctx) -> Option<Vec<Raw>> {
    if ctx.cancel.load(Ordering::Relaxed) {
        return Some(Vec::new());
    }
    let rd = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => {
            ctx.denied.fetch_add(1, Ordering::Relaxed);
            return None;
        }
    };
    let n = ctx.dirs.fetch_add(1, Ordering::Relaxed) + 1;
    if n % 32 == 0 {
        // try_lock: nunca esperar por causa de um texto de progresso.
        if let Ok(mut c) = ctx.current.try_lock() {
            c.clear();
            c.push_str(&dir.to_string_lossy());
        }
    }

    let mut out: Vec<Raw> = Vec::new();
    let mut subdirs: Vec<(usize, PathBuf)> = Vec::new();
    let (mut files, mut bytes) = (0u64, 0u64);

    for entry in rd {
        let Ok(entry) = entry else {
            ctx.denied.fetch_add(1, Ordering::Relaxed);
            continue;
        };
        let name: Box<str> = entry.file_name().to_string_lossy().into();
        // No Windows, ambos vêm da própria listagem da pasta (sem syscall extra).
        let (is_link, is_dir) = match entry.file_type() {
            Ok(ft) => (ft.is_symlink(), ft.is_dir() && !ft.is_symlink()),
            Err(_) => (false, false),
        };
        let mut m = match entry.metadata() {
            Ok(md) => read_meta(&md, is_dir),
            Err(_) => {
                ctx.denied.fetch_add(1, Ordering::Relaxed);
                Meta { flags: (if is_dir { flags::DIR } else { 0 }) | flags::DENIED, ..Default::default() }
            }
        };
        if is_link {
            m.flags |= flags::LINK;
            m.size = 0;
        }
        if m.flags & flags::DIR == 0 {
            files += 1;
            bytes += m.size;
        } else {
            subdirs.push((out.len(), dir.join(&*name)));
        }
        out.push(Raw { name, size: m.size, modified: m.modified, flags: m.flags, kids: Vec::new() });
    }
    ctx.files.fetch_add(files, Ordering::Relaxed);
    ctx.bytes.fetch_add(bytes, Ordering::Relaxed);

    match subdirs.len() {
        0 => {}
        1 => {
            // Corrente de uma pasta só: sem custo de paralelismo.
            let (i, p) = &subdirs[0];
            attach(&mut out[*i], walk(p, ctx));
        }
        _ => {
            let res: Vec<(usize, Option<Vec<Raw>>)> =
                subdirs.par_iter().map(|(i, p)| (*i, walk(p, ctx))).collect();
            for (i, kids) in res {
                attach(&mut out[i], kids);
            }
        }
    }
    Some(out)
}

fn attach(node: &mut Raw, kids: Option<Vec<Raw>>) {
    match kids {
        Some(k) => node.kids = k,
        None => node.flags |= flags::DENIED,
    }
}
