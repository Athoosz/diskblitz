//! Duplicatas por conteúdo, em 3 etapas para ser rápido:
//! 1. agrupa por tamanho (grátis: já está na árvore);
//! 2. hash dos primeiros 64 KB só de quem empatou no tamanho;
//! 3. hash BLAKE3 do arquivo inteiro só de quem empatou no passo 2.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use rayon::prelude::*;
use serde::Serialize;

use crate::scan::{flags, Tree};

const PARTIAL: u64 = 64 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct DupFile {
    pub id: u32,
    pub path: String,
    pub modified: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DupGroup {
    pub size: u64,
    /// Espaço que seria liberado mantendo só uma cópia.
    pub wasted: u64,
    pub files: Vec<DupFile>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DupProgress {
    pub stage: &'static str,
    pub done: u64,
    pub total: u64,
}

pub struct Candidate {
    pub id: u32,
    pub size: u64,
    pub modified: i64,
    pub path: PathBuf,
}

/// Coleta os candidatos (mesmo tamanho) com a árvore emprestada; o hash roda depois,
/// sem segurar a árvore.
pub fn candidates(tree: &Tree, min_size: u64) -> Vec<Candidate> {
    let mut by_size: HashMap<u64, Vec<u32>> = HashMap::new();
    for (i, n) in tree.nodes.iter().enumerate() {
        if n.is_dir() || n.size < min_size.max(1) || n.has(flags::REMOVED | flags::CLOUD_ONLY | flags::LINK) {
            continue;
        }
        by_size.entry(n.size).or_default().push(i as u32);
    }
    by_size
        .into_values()
        .filter(|v| v.len() > 1)
        .flatten()
        .map(|id| {
            let n = &tree.nodes[id as usize];
            Candidate { id, size: n.size, modified: n.modified, path: tree.path_of(id) }
        })
        .collect()
}

fn hash(path: &Path, limit: Option<u64>) -> Option<[u8; 32]> {
    let f = File::open(path).ok()?;
    let mut r = BufReader::with_capacity(256 * 1024, f);
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut left = limit.unwrap_or(u64::MAX);
    while left > 0 {
        let want = buf.len().min(left.min(usize::MAX as u64) as usize);
        let n = r.read(&mut buf[..want]).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        left -= n as u64;
    }
    Some(*h.finalize().as_bytes())
}

pub fn find(
    cands: Vec<Candidate>,
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(DupProgress) + Sync),
) -> Result<Vec<DupGroup>, String> {
    // Etapa 2: hash parcial
    let total = cands.len() as u64;
    let done = AtomicU64::new(0);
    let partial: Vec<(usize, Option<[u8; 32]>)> = cands
        .par_iter()
        .enumerate()
        .map(|(i, c)| {
            if cancel.load(Ordering::Relaxed) {
                return (i, None);
            }
            let h = hash(&c.path, Some(PARTIAL));
            let d = done.fetch_add(1, Ordering::Relaxed) + 1;
            if d % 256 == 0 {
                on_progress(DupProgress { stage: "Comparando o início dos arquivos", done: d, total });
            }
            (i, h)
        })
        .collect();
    if cancel.load(Ordering::Relaxed) {
        return Err("Busca cancelada.".into());
    }
    let mut groups: HashMap<(u64, [u8; 32]), Vec<usize>> = HashMap::new();
    for (i, h) in partial {
        if let Some(h) = h {
            groups.entry((cands[i].size, h)).or_default().push(i);
        }
    }

    // Etapa 3: hash completo (só se o arquivo for maior que o trecho já lido)
    let need_full: Vec<usize> = groups
        .values()
        .filter(|v| v.len() > 1)
        .flatten()
        .copied()
        .filter(|&i| cands[i].size > PARTIAL)
        .collect();
    let total_full = need_full.len() as u64;
    let done_full = AtomicU64::new(0);
    let full: HashMap<usize, Option<[u8; 32]>> = need_full
        .par_iter()
        .map(|&i| {
            if cancel.load(Ordering::Relaxed) {
                return (i, None);
            }
            let h = hash(&cands[i].path, None);
            let d = done_full.fetch_add(1, Ordering::Relaxed) + 1;
            if d % 32 == 0 {
                on_progress(DupProgress { stage: "Comparando o conteúdo completo", done: d, total: total_full });
            }
            (i, h)
        })
        .collect();
    if cancel.load(Ordering::Relaxed) {
        return Err("Busca cancelada.".into());
    }

    let mut final_groups: HashMap<(u64, [u8; 32]), Vec<usize>> = HashMap::new();
    for ((size, ph), members) in groups.into_iter().filter(|(_, v)| v.len() > 1) {
        for i in members {
            let key = if size > PARTIAL {
                match full.get(&i).copied().flatten() {
                    Some(h) => h,
                    None => continue, // não deu para ler: fica de fora
                }
            } else {
                ph
            };
            final_groups.entry((size, key)).or_default().push(i);
        }
    }

    let mut out: Vec<DupGroup> = final_groups
        .into_iter()
        .filter(|(_, v)| v.len() > 1)
        .map(|((size, _), v)| {
            let mut files: Vec<DupFile> = v
                .iter()
                .map(|&i| DupFile {
                    id: cands[i].id,
                    path: cands[i].path.to_string_lossy().into_owned(),
                    modified: cands[i].modified,
                })
                .collect();
            // Mais recente primeiro (é o que a interface sugere manter).
            files.sort_unstable_by(|a, b| b.modified.cmp(&a.modified));
            DupGroup { size, wasted: size * (files.len() as u64 - 1), files }
        })
        .collect();
    out.sort_unstable_by(|a, b| b.wasted.cmp(&a.wasted));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::tests::scan_dir;
    use std::fs;

    #[test]
    fn so_conteudo_igual_e_duplicata() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        let big: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let mut big_diff = big.clone();
        *big_diff.last_mut().unwrap() ^= 1; // mesmo tamanho e mesmo início, final diferente
        fs::write(p.join("a.bin"), &big).unwrap();
        fs::write(p.join("b.bin"), &big).unwrap();
        fs::write(p.join("c.bin"), &big_diff).unwrap();
        fs::write(p.join("x.txt"), b"ola").unwrap();
        fs::write(p.join("y.txt"), b"tch").unwrap(); // mesmo tamanho, conteúdo diferente

        let t = scan_dir(p);
        let groups = find(candidates(&t, 1), &AtomicBool::new(false), &|_| {}).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].files.len(), 2);
        assert_eq!(groups[0].wasted, 200_000);
        let names: Vec<String> = groups[0]
            .files
            .iter()
            .map(|f| Path::new(&f.path).file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"a.bin".to_string()) && names.contains(&"b.bin".to_string()));
    }
}
