// Filtro comum das listas: nome, tamanho mínimo e ordem.

export interface ListFilter { query: string; minMb: number; sort: 'size' | 'name' }

export const noFilter = (): ListFilter => ({ query: '', minMb: 0, sort: 'size' });

export const isFiltering = (f: ListFilter) => f.query.trim() !== '' || f.minMb > 0;

/** Sem diferenciar maiúsculas nem acentos ("videos" acha "Vídeos"). */
const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

export function applyFilter<T>(items: T[], f: ListFilter, text: (t: T) => string, size: (t: T) => number): T[] {
  const q = fold(f.query.trim());
  const min = f.minMb * 1024 * 1024;
  const out = items.filter((t) => size(t) >= min && (!q || fold(text(t)).includes(q)));
  return out.sort(f.sort === 'name'
    ? (a, b) => text(a).localeCompare(text(b), 'pt-BR', { numeric: true })
    : (a, b) => size(b) - size(a));
}
