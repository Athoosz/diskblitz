// Treemap "squarified" (Bruls, Huizing & van Wijk): retângulos o mais quadrados possível.
// Entrada: valores ordenados do maior para o menor. Saída: um retângulo por valor, na mesma ordem.

export interface Rect { x: number; y: number; w: number; h: number }

function worst(row: number[], side: number): number {
  let sum = 0, max = 0, min = Infinity;
  for (const a of row) { sum += a; if (a > max) max = a; if (a < min) min = a; }
  const s2 = sum * sum, w2 = side * side;
  return Math.max((w2 * max) / s2, s2 / (w2 * min));
}

function layoutRow(row: number[], r: Rect, out: Rect[]): Rect {
  const sum = row.reduce((a, b) => a + b, 0);
  if (r.w >= r.h) {
    const colW = sum / r.h;
    let y = r.y;
    for (const a of row) { const h = a / colW; out.push({ x: r.x, y, w: colW, h }); y += h; }
    return { x: r.x + colW, y: r.y, w: r.w - colW, h: r.h };
  }
  const rowH = sum / r.w;
  let x = r.x;
  for (const a of row) { const w = a / rowH; out.push({ x, y: r.y, w, h: rowH }); x += w; }
  return { x: r.x, y: r.y + rowH, w: r.w, h: r.h - rowH };
}

export function squarify(values: number[], rect: Rect): Rect[] {
  const total = values.reduce((a, b) => a + b, 0);
  if (!total || rect.w <= 0 || rect.h <= 0) return [];
  const scale = (rect.w * rect.h) / total;
  const areas = values.map((v) => v * scale);
  const out: Rect[] = [];
  let r = { ...rect }, row: number[] = [], i = 0;
  while (i < areas.length) {
    const side = Math.min(r.w, r.h);
    const a = areas[i];
    if (row.length === 0 || worst([...row, a], side) <= worst(row, side)) { row.push(a); i++; }
    else { r = layoutRow(row, r, out); row = []; }
  }
  if (row.length) layoutRow(row, r, out);
  return out;
}
