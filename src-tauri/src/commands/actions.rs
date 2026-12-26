//! Ações no disco: mover para a Lixeira e mostrar no Explorer. Nunca apaga de forma permanente.

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use super::{no_scan, AppState, BusyGuard};
use crate::history::{self, Entry};
use crate::safety;
use crate::trasher::{self, best_effort, Mode, Outcome};
use crate::{analysis, rules};

#[derive(Serialize)]
pub struct Failure {
    path: String,
    reason: String,
}

#[derive(Serialize)]
pub struct TrashResult {
    freed: u64,
    moved: Vec<u32>,
    /// Itens pulados (em uso, sem permissão...). Lista limitada: o total certo está em `skipped`.
    failed: Vec<Failure>,
    skipped: u32,
}

/// Andamento da limpeza (evento `trash-progress`): quantos itens já foram tentados e qual é o atual.
#[derive(Serialize, Clone)]
struct TrashProgress {
    done: u32,
    current: String,
}

/// Quantos itens pulados a interface recebe com detalhe (o resto só entra na contagem).
const MAX_FAILURES: usize = 100;

/// Traduz o erro do Windows para algo que uma pessoa entenda.
fn friendly_reason(error: &str) -> &'static str {
    let e = error.to_lowercase();
    if e.contains("in use") {
        "Está em uso por outro programa. Feche-o e tente de novo."
    } else if e.contains("too large") || e.contains("too deep") {
        "Não cabe na Lixeira (grande demais ou caminho muito longo)."
    } else if e.contains("recycle bin") {
        "A Lixeira não está disponível neste disco."
    } else if e.contains("elevation") || e.contains("denied") || e.contains("read-only") {
        "Sem permissão do Windows para mover este item."
    } else {
        "O Windows não deixou mover (pode estar em uso)."
    }
}

/// Move itens para a Lixeira do Windows. Nunca apaga de forma permanente.
/// O que estiver em uso é pulado e o resto segue: uma pasta com um arquivo aberto
/// não impede a limpeza dos demais.
#[tauri::command]
pub async fn move_to_trash(app: AppHandle, state: State<'_, AppState>, ids: Vec<u32>) -> Result<TrashResult, String> {
    let _busy = BusyGuard::take(&state.busy)?;
    let home = dirs::home_dir();

    // 1) Valida tudo com a árvore só para leitura.
    let (jobs, mut failed) = {
        let guard = state.tree.read().unwrap();
        let t = guard.as_ref().ok_or_else(no_scan)?;
        let set: std::collections::HashSet<u32> = ids.iter().copied().collect();
        // Itens reconhecidos como cache podem ser limpos pela metade; o resto vai inteiro ou não vai.
        let caches: std::collections::HashSet<u32> = analysis::find_junk(t)
            .into_iter()
            .filter(|j| rules::allows_partial(j.rule_id))
            .map(|j| j.id)
            .collect();
        let mut jobs: Vec<(u32, PathBuf, Mode)> = Vec::new();
        let mut failed = Vec::new();
        for &id in &ids {
            if !t.is_alive(id) || id == 0 {
                continue;
            }
            // Se um ancestral também foi escolhido, ele já leva este junto.
            let anc = t.ancestry(id);
            if anc[..anc.len() - 1].iter().any(|a| set.contains(a)) {
                continue;
            }
            let path = t.path_of(id);
            match safety::check_deletable(&path, &t.root_path, home.as_deref()) {
                Ok(()) => {
                    let mode = if trasher::keeps_folder(&path) {
                        Mode::ContentsOnly
                    } else if caches.contains(&id) || trasher::inside_temp(&path) {
                        Mode::Partial
                    } else {
                        Mode::Whole
                    };
                    jobs.push((id, path, mode));
                }
                Err(reason) => failed.push(Failure { path: path.to_string_lossy().into_owned(), reason }),
            }
        }
        (jobs, failed)
    };

    // 2) Move um por um (um erro não impede os outros), fora do lock.
    let emitter = app.clone();
    let results = tauri::async_runtime::spawn_blocking(move || {
        let done = std::cell::Cell::new(0u32);
        let last_emit = std::cell::Cell::new(std::time::Instant::now());
        let del = |p: &Path| {
            done.set(done.get() + 1);
            // No máximo ~8 avisos por segundo, para não sobrecarregar a interface.
            if last_emit.get().elapsed() >= std::time::Duration::from_millis(120) {
                last_emit.set(std::time::Instant::now());
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let _ = emitter.emit("trash-progress", TrashProgress { done: done.get(), current: name });
            }
            trash::delete(p).map_err(|e| e.to_string())
        };
        jobs.into_iter()
            .map(|(id, path, mode)| {
                let mut out = Outcome::default();
                best_effort(&path, mode, &del, &mut out);
                (id, path, out)
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|e| e.to_string())?;

    // 3) Atualiza a árvore.
    let mut guard = state.tree.write().unwrap();
    let t = guard.as_mut().ok_or_else(no_scan)?;
    let mut freed = 0;
    let mut moved = Vec::new();
    for (id, path, out) in results {
        for m in &out.moved {
            let target = if *m == path { Some(id) } else { m.strip_prefix(&path).ok().and_then(|rel| t.descend(id, rel)) };
            if let Some(n) = target {
                freed += t.remove(n);
                moved.push(n);
            }
        }
        for (p, e) in out.failed {
            failed.push(Failure {
                path: p.to_string_lossy().into_owned(),
                reason: friendly_reason(&e).into(),
            });
        }
    }
    if freed > 0 {
        if let Some(file) = super::history::file(&app) {
            let when = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            // Histórico é um extra: se não der para gravar, a limpeza continua válida.
            let _ = history::append(&file, Entry { when, freed, items: moved.len() as u32 });
        }
    }
    let skipped = failed.len() as u32;
    failed.truncate(MAX_FAILURES);
    Ok(TrashResult { freed, moved, failed, skipped })
}

/// Abre o Explorer com o item selecionado.
#[tauri::command]
pub fn reveal(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    explorer(state, id, false)
}

/// Abre o conteúdo de uma pasta no Explorer. Um ARQUIVO nunca é aberto/executado:
/// só é mostrado dentro da pasta dele.
#[tauri::command]
pub fn open_folder(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    explorer(state, id, true)
}

fn explorer(state: State<'_, AppState>, id: u32, enter: bool) -> Result<(), String> {
    let path = {
        let guard = state.tree.read().unwrap();
        let t = guard.as_ref().ok_or_else(no_scan)?;
        if !t.is_alive(id) {
            return Err("Item não existe mais.".into());
        }
        t.path_of(id)
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer.exe")
            .raw_arg(if enter && path.is_dir() {
                format!("\"{}\"", path.display())
            } else {
                format!("/select,\"{}\"", path.display())
            })
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let _ = (path, enter);
    }
    Ok(())
}
