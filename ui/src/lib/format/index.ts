// Formatação de números, tamanhos e datas em português.

const nf = new Intl.NumberFormat('pt-BR');
export const num = (n: number) => nf.format(n);

export function bytes(n: number): string {
  if (!n) return '0 B';
  const u = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  while (n >= 1024 && i < u.length - 1) { n /= 1024; i++; }
  const d = i === 0 ? 0 : n < 10 ? 1 : 0;
  return n.toLocaleString('pt-BR', { maximumFractionDigits: d, minimumFractionDigits: d }) + ' ' + u[i];
}

export function age(secs: number, now = Date.now() / 1000): string {
  if (!secs) return '—';
  const d = Math.floor((now - secs) / 86400);
  if (d < 1) return 'hoje';
  if (d < 2) return 'ontem';
  if (d < 31) return `há ${d} dias`;
  if (d < 365) { const m = Math.floor(d / 30); return `há ${m} ${m === 1 ? 'mês' : 'meses'}`; }
  const y = Math.floor(d / 365);
  return `há ${y} ${y === 1 ? 'ano' : 'anos'}`;
}

export const date = (secs: number) => (secs ? new Date(secs * 1000).toLocaleDateString('pt-BR') : '—');

export const pct = (a: number, b: number) => (b ? Math.max(0, Math.min(100, (a / b) * 100)) : 0);

export function duration(ms: number): string {
  const s = Math.max(0, Math.round(ms / 1000));
  const m = Math.floor(s / 60);
  return m ? `${m} min ${String(s % 60).padStart(2, '0')} s` : `${s} s`;
}

export const lastPart = (path: string) => path.split('\\').pop() ?? path;
