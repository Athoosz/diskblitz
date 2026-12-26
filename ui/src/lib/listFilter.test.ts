import { describe, expect, it } from 'vitest';
import { applyFilter, noFilter } from './listFilter';

const items = [{ n: 'b.txt', s: 10 }, { n: 'Vídeos', s: 5 * 1024 * 1024 }, { n: 'a.txt', s: 20 }];
const run = (f: Partial<ReturnType<typeof noFilter>>) =>
  applyFilter(items, { ...noFilter(), ...f }, (i) => i.n, (i) => i.s).map((i) => i.n);

describe('applyFilter', () => {
  it('filtra por nome e tamanho e ordena', () => {
    expect(run({})).toEqual(['Vídeos', 'a.txt', 'b.txt']);
    expect(run({ sort: 'name' })).toEqual(['a.txt', 'b.txt', 'Vídeos']);
    expect(run({ query: ' videos ' })).toEqual(['Vídeos']);
    expect(run({ minMb: 1 })).toEqual(['Vídeos']);
    expect(items[0].n).toBe('b.txt'); // não mexe na lista original
  });
});
