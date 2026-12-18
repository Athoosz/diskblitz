import { describe, expect, it } from 'vitest';
import { age, bytes, duration, pct } from './index';

describe('format', () => {
  it('bytes', () => {
    expect(bytes(0)).toBe('0 B');
    expect(bytes(1536)).toBe('1,5 KB');
    expect(bytes(5 * 1024 ** 3)).toBe('5,0 GB');
  });
  it('idade', () => {
    const now = 1_000_000_000;
    expect(age(now - 100, now)).toBe('hoje');
    expect(age(now - 86400 * 400, now)).toBe('há 1 ano');
  });
  it('duração e porcentagem', () => {
    expect(duration(65_000)).toBe('1 min 05 s');
    expect(pct(50, 0)).toBe(0);
    expect(pct(150, 100)).toBe(100);
  });
});
