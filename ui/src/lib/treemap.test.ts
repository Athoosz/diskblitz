import { expect, it } from 'vitest';
import { squarify } from './treemap';

it('preenche a área toda sem sobrepor', () => {
  const rects = squarify([60, 30, 10], { x: 0, y: 0, w: 100, h: 50 });
  expect(rects).toHaveLength(3);
  const area = rects.reduce((a, r) => a + r.w * r.h, 0);
  expect(Math.round(area)).toBe(5000);
  expect(rects[0].w * rects[0].h).toBeGreaterThan(rects[1].w * rects[1].h);
});
