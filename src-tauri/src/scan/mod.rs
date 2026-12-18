//! Varredura paralela do disco → árvore compacta em arena (`tree.rs` = estrutura, `walker.rs` = percurso).
//!
//! - Cada pasta é lida com `std::fs::read_dir`. No Windows, a própria listagem já devolve
//!   tamanho, data e atributos de cada arquivo, então NÃO há chamada extra ao disco por
//!   arquivo (a biblioteca `jwalk`, usada antes, fazia um `symlink_metadata` por arquivo,
//!   o que dominava o tempo da análise).
//! - As subpastas são processadas em paralelo (rayon, com mais threads que núcleos, porque
//!   o trabalho espera o disco); o progresso é lido de contadores atômicos por outra thread.
//! - Links simbólicos e junctions NÃO são seguidos (evita contar o mesmo espaço duas vezes
//!   e loops infinitos).
//! - Arquivos "somente online" do OneDrive contam como 0 bytes locais.

mod tree;
mod walker;

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

pub use tree::{flags, Node, Tree, NONE};
use walker::{walk, Ctx, Raw};

#[derive(Debug, Clone, Default, Serialize)]
pub struct Progress {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    /// Pastas/arquivos que o Windows não deixou ler.
    pub denied: u64,
    /// Total esperado em bytes (0 = desconhecido). Só existe quando se analisa um disco inteiro:
    /// espaço usado do disco, o que permite mostrar uma porcentagem aproximada.
    pub estimated: u64,
    pub current: String,
}

/// Espaço usado do disco, se `root` for a raiz de um disco (senão 0 = desconhecido).
pub(crate) fn drive_used(root: &Path) -> u64 {
    if root.parent().is_some() {
        return 0;
    }
    let total = fs2::total_space(root).unwrap_or(0);
    let free = fs2::available_space(root).unwrap_or(0);
    total.saturating_sub(free)
}

/// Analisa `root`. `on_progress` é chamado ~8x por segundo.
pub fn scan(
    root: &Path,
    cancel: Arc<AtomicBool>,
    mut on_progress: impl FnMut(&Progress),
) -> Result<Tree, String> {
    if !root.is_dir() {
        return Err(format!("A pasta não existe ou não pode ser lida: {}", root.display()));
    }
    if let Err(e) = std::fs::read_dir(root) {
        return Err(format!("Sem permissão para ler {}: {e}", root.display()));
    }
    let start = Instant::now();
    let estimated = drive_used(root);

    // Mais threads que núcleos: boa parte do tempo é espera do disco. (`DISKBLITZ_THREADS` é só
    // para ajuste fino/benchmark.)
    let threads = std::env::var("DISKBLITZ_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get() * 2).unwrap_or(8))
        .clamp(2, 64);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .stack_size(16 * 1024 * 1024) // pastas bem aninhadas
        .build()
        .map_err(|e| e.to_string())?;

    let ctx = Ctx {
        cancel: cancel.clone(),
        files: AtomicU64::new(0),
        dirs: AtomicU64::new(0),
        bytes: AtomicU64::new(0),
        denied: AtomicU64::new(0),
        current: Mutex::new(String::new()),
    };

    // A varredura roda no pool; esta thread só acompanha e reporta o progresso.
    let top: Vec<Raw> = std::thread::scope(|s| {
        let (tx, rx) = mpsc::channel();
        let (ctx_ref, pool_ref) = (&ctx, &pool);
        s.spawn(move || {
            let r = pool_ref.install(|| walk(root, ctx_ref)).unwrap_or_default();
            let _ = tx.send(r);
        });
        loop {
            match rx.recv_timeout(Duration::from_millis(120)) {
                Ok(r) => break r,
                Err(mpsc::RecvTimeoutError::Timeout) => on_progress(&ctx.snapshot(estimated)),
                Err(mpsc::RecvTimeoutError::Disconnected) => break Vec::new(),
            }
        }
    });
    if cancel.load(Ordering::Relaxed) {
        return Err("Análise cancelada.".into());
    }

    // Achata a árvore em arena. Filhos sempre recebem índice maior que o do pai.
    let mut nodes: Vec<Node> = Vec::with_capacity(ctx.files.load(Ordering::Relaxed) as usize + ctx.dirs.load(Ordering::Relaxed) as usize + 1);
    nodes.push(Node {
        name: root.to_string_lossy().into(),
        parent: NONE,
        size: 0,
        files: 0,
        modified: 0,
        flags: flags::DIR,
        children: vec![],
    });
    let mut stack: Vec<(Vec<Raw>, u32)> = vec![(top, 0)];
    while let Some((kids, parent)) = stack.pop() {
        nodes[parent as usize].children.reserve(kids.len());
        for raw in kids {
            let id = nodes.len() as u32;
            let is_dir = raw.flags & flags::DIR != 0;
            nodes.push(Node {
                name: raw.name,
                parent,
                size: raw.size,
                files: if is_dir { 0 } else { 1 },
                modified: raw.modified,
                flags: raw.flags,
                children: vec![],
            });
            nodes[parent as usize].children.push(id);
            if !raw.kids.is_empty() {
                stack.push((raw.kids, id));
            }
        }
    }

    // Somar de trás para frente propaga os totais até a raiz.
    for i in (1..nodes.len()).rev() {
        let (size, files, modified, parent) = {
            let n = &nodes[i];
            (n.size, n.files, n.modified, n.parent as usize)
        };
        let p = &mut nodes[parent];
        p.size += size;
        p.files += files;
        if modified > p.modified {
            p.modified = modified;
        }
    }
    let sizes: Vec<u64> = nodes.iter().map(|n| n.size).collect();
    for n in nodes.iter_mut() {
        n.children
            .sort_unstable_by(|a, b| sizes[*b as usize].cmp(&sizes[*a as usize]));
    }

    let mut last = ctx.snapshot(estimated);
    last.current.clear();
    on_progress(&last);

    Ok(Tree {
        root_path: root.to_path_buf(),
        nodes,
        errors: ctx.denied.load(Ordering::Relaxed),
        elapsed_ms: start.elapsed().as_millis() as u64,
        // não conta a raiz
        dirs: ctx.dirs.load(Ordering::Relaxed).saturating_sub(1),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::fs;

    pub fn write(path: &Path, bytes: usize) {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).unwrap();
        }
        fs::write(path, vec![7u8; bytes]).unwrap();
    }

    pub fn scan_dir(root: &Path) -> Tree {
        scan(root, Arc::new(AtomicBool::new(false)), |_| {}).unwrap()
    }

    pub fn find(tree: &Tree, name: &str) -> u32 {
        tree.nodes.iter().position(|n| &*n.name == name).unwrap() as u32
    }

    #[test]
    fn soma_tamanhos_e_ordena() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("a/grande.bin"), 5000);
        write(&d.path().join("a/b/pequeno.bin"), 100);
        write(&d.path().join("solto.txt"), 10);

        let t = scan_dir(d.path());
        assert_eq!(t.root().size, 5110);
        assert_eq!(t.root().files, 3);
        let a = find(&t, "a");
        assert_eq!(t.nodes[a as usize].size, 5100);
        // maior primeiro
        assert_eq!(t.root().children[0], a);
        assert!(t.path_of(find(&t, "pequeno.bin")).ends_with("a/b/pequeno.bin"));
    }

    #[test]
    fn muitas_pastas_em_paralelo_somam_certo() {
        let d = tempfile::tempdir().unwrap();
        for i in 0..60usize {
            for j in 0..5 {
                write(&d.path().join(format!("d{i}/s{j}/f.bin")), 10 + i);
            }
        }
        let t = scan_dir(d.path());
        assert_eq!(t.root().files, 300);
        let expected: u64 = (0..60u64).map(|i| 5 * (10 + i)).sum();
        assert_eq!(t.root().size, expected);
        assert_eq!(t.dirs, 60 + 300);
        // todo filho tem índice maior que o pai (a soma de trás para frente depende disso)
        assert!(t.nodes.iter().enumerate().skip(1).all(|(i, n)| (n.parent as usize) < i));
    }

    #[test]
    fn pasta_vazia_e_pastas_aninhadas() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("vazia")).unwrap();
        write(&d.path().join("x/y/z/w/f.bin"), 42);
        let t = scan_dir(d.path());
        assert_eq!(t.root().size, 42);
        assert_eq!(t.nodes[find(&t, "vazia") as usize].size, 0);
        assert_eq!(t.nodes[find(&t, "x") as usize].size, 42);
    }

    #[test]
    fn remover_desconta_dos_ancestrais() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("a/b/x.bin"), 1000);
        write(&d.path().join("a/y.bin"), 200);
        let mut t = scan_dir(d.path());
        let b = find(&t, "b");
        assert_eq!(t.remove(b), 1000);
        assert_eq!(t.root().size, 200);
        assert!(!t.is_alive(find(&t, "x.bin")));
        assert_eq!(t.remove(b), 0, "remover duas vezes não desconta de novo");
    }

    #[test]
    fn cancelar_interrompe() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("a.bin"), 1);
        let r = scan(d.path(), Arc::new(AtomicBool::new(true)), |_| {});
        assert!(r.is_err());
    }
}
