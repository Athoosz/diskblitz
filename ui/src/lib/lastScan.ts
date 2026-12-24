// Resumo da última análise, mostrado na tela inicial. Fica só neste computador (localStorage)
// e guarda apenas a pasta analisada, nomes de regras e tamanhos: nenhum nome de arquivo.
import type { JunkHit, Safety, Summary } from './types';

export interface LastScan {
  when: number; // ms
  root: string;
  safe: number;
  review: number;
  forgotten: number;
  top: { name: string; size: number; safety: Safety }[];
}

const KEY = 'diskblitz.lastScan';

export function summarize(summary: Summary, junk: JunkHit[], forgotten: number, when = Date.now()): LastScan {
  const rules = new Map<string, { name: string; size: number; safety: Safety }>();
  let safe = 0, review = 0;
  for (const j of junk) {
    if (j.safety === 'sistema') continue;
    if (j.safety === 'seguro') safe += j.size; else review += j.size;
    const r = rules.get(j.rule_id) ?? { name: j.rule_name, size: 0, safety: j.safety };
    r.size += j.size;
    rules.set(j.rule_id, r);
  }
  const top = [...rules.values()].sort((a, b) => b.size - a.size).slice(0, 4);
  return { when, root: summary.root, safe, review, forgotten, top };
}

export function saveLastScan(scan: LastScan) {
  try { localStorage.setItem(KEY, JSON.stringify(scan)); } catch { /* sem espaço: é só um extra */ }
}

export function loadLastScan(): LastScan | null {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? 'null');
    return v && typeof v.root === 'string' && Array.isArray(v.top) ? v : null;
  } catch {
    return null;
  }
}
