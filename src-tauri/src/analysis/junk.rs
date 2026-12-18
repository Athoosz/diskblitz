//! Lixo conhecido: aplica as regras de `rules` à árvore, com contexto (irmãos e caminho).

use serde::Serialize;

use super::{now_secs, DAY};
use crate::rules::{self, Safety};
use crate::safety;
use crate::scan::{flags, Tree};

const SYSTEM_RESTORE: &str =
    "Fica numa pasta do Windows ou de programas: o DiskBlitz não apaga aqui. Use a Limpeza de Disco (\"Limpar arquivos do sistema\").";


#[derive(Debug, Clone, Serialize)]
pub struct JunkHit {
    pub id: u32,
    pub path: String,
    pub size: u64,
    pub files: u32,
    pub modified: i64,
    pub is_dir: bool,
    pub rule_id: &'static str,
    pub group: &'static str,
    pub rule_name: &'static str,
    pub what: &'static str,
    pub safety: Safety,
    pub restore: &'static str,
    /// Quando preenchido, apagar é uma escolha do usuário e a interface pede confirmação explícita.
    pub caution: Option<&'static str>,
}

pub fn find_junk(tree: &Tree) -> Vec<JunkHit> {
    let now = now_secs();
    let mut out = Vec::new();
    let mut path = tree.root_path.to_string_lossy().to_lowercase();
    walk_junk(tree, 0, &mut path, now, &mut out);
    out.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    out
}

fn walk_junk(tree: &Tree, id: u32, path: &mut String, now: i64, out: &mut Vec<JunkHit>) {
    let node = &tree.nodes[id as usize];
    let names: Vec<String> = node
        .children
        .iter()
        .map(|&c| tree.nodes[c as usize].name.to_lowercase())
        .collect();
    for (i, &c) in node.children.iter().enumerate() {
        let ch = &tree.nodes[c as usize];
        if ch.has(flags::REMOVED) {
            continue;
        }
        let len = path.len();
        if !path.ends_with('\\') {
            path.push('\\');
        }
        path.push_str(&names[i]);

        // Programas instalados (ex.: pacotes globais do npm): nem eles nem nada dentro é lixo.
        if ch.is_dir() && rules::is_never_junk(path) {
            path.truncate(len);
            continue;
        }
        let rule = if ch.is_dir() {
            rules::match_dir(&names[i], &names, path)
        } else {
            let age = if ch.modified > 0 { (now - ch.modified) / DAY } else { 0 };
            rules::match_file(&names[i], path, ch.size, age)
        };
        match rule {
            Some(r) if ch.size > 0 => {
                // Dentro de pastas do Windows/programas: só explicamos, nunca oferecemos apagar.
                let sys = r.safety != Safety::Sistema && safety::is_system_path(path);
                out.push(JunkHit {
                    id: c,
                    path: tree.path_of(c).to_string_lossy().into_owned(),
                    size: ch.size,
                    files: ch.files,
                    modified: ch.modified,
                    is_dir: ch.is_dir(),
                    rule_id: r.id,
                    group: r.group,
                    rule_name: r.name,
                    what: r.what,
                    safety: if sys { Safety::Sistema } else { r.safety },
                    restore: if sys { SYSTEM_RESTORE } else { r.restore },
                    caution: rules::caution(r.id),
                });
            }
            // Pasta reconhecida (mesmo vazia): não procurar mais nada dentro dela.
            Some(_) => {}
            None if ch.is_dir() && !ch.has(flags::LINK) => walk_junk(tree, c, path, now, out),
            None => {}
        }
        path.truncate(len);
    }
}
