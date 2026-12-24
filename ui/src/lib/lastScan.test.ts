import { describe, expect, it } from 'vitest';
import { summarize } from './lastScan';
import type { JunkHit, Summary } from './types';

const hit = (rule_id: string, size: number, safety: JunkHit['safety']) =>
  ({ rule_id, rule_name: rule_id, size, safety }) as JunkHit;

describe('summarize', () => {
  it('soma por segurança, agrupa por regra e ignora o que é do sistema', () => {
    const s = summarize({ root: 'C:\\' } as Summary,
      [hit('a', 10, 'seguro'), hit('a', 5, 'seguro'), hit('b', 40, 'revisar'), hit('c', 99, 'sistema')], 7, 1);
    expect(s).toMatchObject({ root: 'C:\\', safe: 15, review: 40, forgotten: 7, when: 1 });
    expect(s.top.map((t) => [t.name, t.size])).toEqual([['b', 40], ['a', 15]]);
  });
});
