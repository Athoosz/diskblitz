//! Totais por tipo de arquivo e os maiores arquivos.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use serde::Serialize;

use super::forgotten::{item, Forgotten};
use super::{category, category_label, now_secs, DAY};
use crate::scan::{flags, Tree};

#[derive(Debug, Clone, Serialize)]
pub struct CategoryTotal {
    pub category: &'static str,
    pub label: &'static str,
    pub size: u64,
    pub files: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Overview {
    pub categories: Vec<CategoryTotal>,
    pub largest: Vec<Forgotten>,
}

/// Filtros da lista de maiores arquivos. Vazio = sem filtro.
#[derive(Debug, Default, Clone, Copy)]
pub struct Filter<'a> {
    pub category: Option<&'a str>,
    /// Trecho do nome do arquivo, sem diferenciar maiúsculas.
    pub query: &'a str,
    /// Só arquivos sem modificação há pelo menos tantos dias.
    pub min_age_days: u32,
}

/// Os `top` maiores arquivos que passam no filtro. Filtra ANTES de cortar, para que
/// um tipo pequeno (músicas, por exemplo) também tenha a sua lista.
pub fn largest(tree: &Tree, filter: Filter, top: usize) -> Vec<Forgotten> {
    let query = filter.query.trim().to_lowercase();
    let cutoff = now_secs() - filter.min_age_days as i64 * DAY;
    // Min-heap dos maiores arquivos.
    let mut heap = BinaryHeap::with_capacity(top + 1);
    for (i, n) in tree.nodes.iter().enumerate() {
        if n.is_dir() || n.has(flags::REMOVED) || n.size == 0 {
            continue;
        }
        // Só calcula categoria e nome de quem ainda pode entrar na lista.
        if heap.len() == top && heap.peek().is_some_and(|&Reverse((s, _))| n.size <= s) {
            continue;
        }
        if filter.min_age_days > 0 && !(n.modified > 0 && n.modified < cutoff) {
            continue;
        }
        if filter.category.is_some_and(|c| c != category(&n.name)) {
            continue;
        }
        if !query.is_empty() && !n.name.to_lowercase().contains(&query) {
            continue;
        }
        heap.push(Reverse((n.size, i as u32)));
        if heap.len() > top {
            heap.pop();
        }
    }
    let mut out: Vec<Forgotten> = heap
        .into_iter()
        .map(|Reverse((_, id))| item(tree, id, category(&tree.nodes[id as usize].name)))
        .collect();
    out.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    out
}

pub fn overview(tree: &Tree, top: usize) -> Overview {
    let mut totals: HashMap<&'static str, (u64, u64)> = HashMap::new();
    for n in tree.nodes.iter() {
        if n.is_dir() || n.has(flags::REMOVED) || n.size == 0 {
            continue;
        }
        let e = totals.entry(category(&n.name)).or_default();
        e.0 += n.size;
        e.1 += 1;
    }
    let mut categories: Vec<CategoryTotal> = totals
        .into_iter()
        .map(|(c, (size, files))| CategoryTotal { category: c, label: category_label(c), size, files })
        .collect();
    categories.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    Overview { categories, largest: largest(tree, Filter::default(), top) }
}
