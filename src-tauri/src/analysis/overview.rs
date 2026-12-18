//! Totais por tipo de arquivo e os maiores arquivos.

use serde::Serialize;

use super::forgotten::{item, Forgotten};
use super::{category, category_label};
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

pub fn overview(tree: &Tree, top: usize) -> Overview {
    use std::collections::HashMap;
    let mut totals: HashMap<&'static str, (u64, u64)> = HashMap::new();
    // Min-heap dos maiores arquivos.
    let mut heap: std::collections::BinaryHeap<std::cmp::Reverse<(u64, u32)>> =
        std::collections::BinaryHeap::with_capacity(top + 1);
    for (i, n) in tree.nodes.iter().enumerate() {
        if n.is_dir() || n.has(flags::REMOVED) || n.size == 0 {
            continue;
        }
        let e = totals.entry(category(&n.name)).or_default();
        e.0 += n.size;
        e.1 += 1;
        heap.push(std::cmp::Reverse((n.size, i as u32)));
        if heap.len() > top {
            heap.pop();
        }
    }
    let mut categories: Vec<CategoryTotal> = totals
        .into_iter()
        .map(|(c, (size, files))| CategoryTotal { category: c, label: category_label(c), size, files })
        .collect();
    categories.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    let mut largest: Vec<Forgotten> = heap
        .into_iter()
        .map(|std::cmp::Reverse((_, id))| item(tree, id, category(&tree.nodes[id as usize].name)))
        .collect();
    largest.sort_unstable_by(|a, b| b.size.cmp(&a.size));
    Overview { categories, largest }
}
