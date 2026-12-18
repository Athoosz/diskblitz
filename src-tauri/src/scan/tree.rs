//! Árvore em arena: nós compactos, caminhos reconstruídos pelos pais.

use std::path::PathBuf;

pub const NONE: u32 = u32::MAX;

pub mod flags {
    pub const DIR: u8 = 1;
    /// Arquivo da nuvem não baixado (não ocupa espaço local).
    pub const CLOUD_ONLY: u8 = 2;
    /// Link simbólico / junction (não seguido).
    pub const LINK: u8 = 4;
    /// Sem permissão para ler.
    pub const DENIED: u8 = 8;
    /// Movido para a Lixeira durante esta sessão.
    pub const REMOVED: u8 = 16;
}

#[derive(Debug, Clone)]
pub struct Node {
    pub name: Box<str>,
    pub parent: u32,
    /// Bytes (para pastas: soma de tudo dentro).
    pub size: u64,
    /// Quantidade de arquivos (para pastas: tudo dentro).
    pub files: u32,
    /// Segundos Unix. Para pastas: a modificação mais recente de qualquer coisa dentro.
    pub modified: i64,
    pub flags: u8,
    /// Filhos ordenados do maior para o menor.
    pub children: Vec<u32>,
}

impl Node {
    pub fn is_dir(&self) -> bool {
        self.flags & flags::DIR != 0
    }
    pub fn has(&self, f: u8) -> bool {
        self.flags & f != 0
    }
}

pub struct Tree {
    pub root_path: PathBuf,
    pub nodes: Vec<Node>,
    pub errors: u64,
    pub elapsed_ms: u64,
    pub dirs: u64,
}

impl Tree {
    pub fn root(&self) -> &Node {
        &self.nodes[0]
    }

    pub fn get(&self, id: u32) -> Option<&Node> {
        self.nodes.get(id as usize)
    }

    pub fn is_alive(&self, id: u32) -> bool {
        self.get(id).map(|n| !n.has(flags::REMOVED)).unwrap_or(false)
    }

    /// Caminho completo reconstruído subindo pelos pais.
    pub fn path_of(&self, id: u32) -> PathBuf {
        let mut parts: Vec<&str> = Vec::new();
        let mut cur = id;
        while cur != 0 && cur != NONE {
            let n = &self.nodes[cur as usize];
            parts.push(&n.name);
            cur = n.parent;
        }
        let mut p = self.root_path.clone();
        for part in parts.iter().rev() {
            p.push(part);
        }
        p
    }

    /// Desce de `id` seguindo os nomes de `rel` (sem diferenciar maiúsculas). `None` se não achar.
    pub fn descend(&self, id: u32, rel: &std::path::Path) -> Option<u32> {
        let mut cur = id;
        for part in rel.components() {
            let name = part.as_os_str().to_string_lossy().to_lowercase();
            cur = *self.nodes[cur as usize]
                .children
                .iter()
                .find(|&&c| self.nodes[c as usize].name.to_lowercase() == name)?;
        }
        Some(cur)
    }

    /// Cadeia de ancestrais (raiz primeiro), incluindo o próprio nó.
    pub fn ancestry(&self, id: u32) -> Vec<u32> {
        let mut out = vec![];
        let mut cur = id;
        while cur != NONE {
            out.push(cur);
            cur = self.nodes[cur as usize].parent;
        }
        out.reverse();
        out
    }

    /// Remove um nó (após ir para a Lixeira) e atualiza o total dos ancestrais.
    /// Retorna os bytes liberados.
    pub fn remove(&mut self, id: u32) -> u64 {
        if id == 0 || !self.is_alive(id) {
            return 0;
        }
        let (size, files, parent) = {
            let n = &self.nodes[id as usize];
            (n.size, n.files, n.parent)
        };
        // Marca o nó e todos os descendentes como removidos.
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            let n = &mut self.nodes[cur as usize];
            n.flags |= flags::REMOVED;
            stack.extend(n.children.iter().copied());
        }
        // Tira do pai e desconta dos ancestrais.
        self.nodes[parent as usize].children.retain(|&c| c != id);
        let mut cur = parent;
        while cur != NONE {
            let n = &mut self.nodes[cur as usize];
            n.size = n.size.saturating_sub(size);
            n.files = n.files.saturating_sub(files);
            cur = n.parent;
        }
        size
    }
}
