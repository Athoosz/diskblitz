//! Histórico do que já foi liberado (um JSON pequeno na pasta de dados do app).
//! Só guarda data, bytes e quantidade de itens: nunca caminhos de arquivos.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Quantos registros guardar (os mais antigos saem primeiro).
const MAX_ENTRIES: usize = 500;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Segundos Unix.
    pub when: i64,
    pub freed: u64,
    pub items: u32,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Summary {
    pub total_freed: u64,
    pub runs: u32,
    pub last: Option<Entry>,
}

/// Lê o histórico; arquivo ausente ou corrompido vira lista vazia (nunca atrapalha o app).
pub fn load(path: &Path) -> Vec<Entry> {
    fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// Acrescenta um registro. Grava em arquivo temporário e renomeia, para não corromper em caso de queda.
pub fn append(path: &Path, entry: Entry) -> std::io::Result<()> {
    let mut all = load(path);
    all.push(entry);
    if all.len() > MAX_ENTRIES {
        all.drain(..all.len() - MAX_ENTRIES);
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec(&all)?)?;
    fs::rename(&tmp, path)
}

pub fn summarize(entries: &[Entry]) -> Summary {
    Summary {
        total_freed: entries.iter().map(|e| e.freed).sum(),
        runs: entries.len() as u32,
        last: entries.last().cloned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acumula_e_resume() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("sub").join("history.json");
        assert_eq!(summarize(&load(&f)).runs, 0, "sem arquivo = vazio");
        append(&f, Entry { when: 1, freed: 100, items: 2 }).unwrap();
        append(&f, Entry { when: 2, freed: 50, items: 1 }).unwrap();
        let s = summarize(&load(&f));
        assert_eq!((s.total_freed, s.runs), (150, 2));
        assert_eq!(s.last.unwrap().when, 2);
    }

    #[test]
    fn arquivo_corrompido_nao_quebra() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("history.json");
        fs::write(&f, "isto não é json").unwrap();
        assert!(load(&f).is_empty());
        append(&f, Entry { when: 1, freed: 5, items: 1 }).unwrap();
        assert_eq!(load(&f).len(), 1);
    }

    #[test]
    fn limita_o_tamanho() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("h.json");
        for i in 0..(MAX_ENTRIES as i64 + 10) {
            append(&f, Entry { when: i, freed: 1, items: 1 }).unwrap();
        }
        let all = load(&f);
        assert_eq!(all.len(), MAX_ENTRIES);
        assert_eq!(all[0].when, 10, "os mais antigos saem");
    }
}
