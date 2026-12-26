//! Comandos chamados pela interface (cada área em seu arquivo). A interface nunca recebe a
//! árvore inteira, só o pedaço que está mostrando.

pub mod actions;
pub mod analyze;
pub mod explore;
pub mod history;
pub mod places;
pub mod programs;
pub mod scan;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use crate::scan::Tree;

/// Estado compartilhado: a árvore da última análise, o cancelamento e o "ocupado".
#[derive(Default)]
pub struct AppState {
    pub(crate) tree: RwLock<Option<Tree>>,
    pub(crate) cancel: Arc<AtomicBool>,
    pub(crate) busy: AtomicBool,
}

/// Libera o "ocupado" ao sair, mesmo em caso de erro.
pub(crate) struct BusyGuard<'a>(&'a AtomicBool);
impl<'a> BusyGuard<'a> {
    pub(crate) fn take(flag: &'a AtomicBool) -> Result<Self, String> {
        if flag.swap(true, Ordering::SeqCst) {
            Err("Já existe uma operação em andamento. Aguarde ou cancele.".into())
        } else {
            Ok(Self(flag))
        }
    }
}
impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

pub(crate) fn no_scan() -> String {
    "Nenhuma análise carregada.".into()
}
