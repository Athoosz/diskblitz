// Programas instalados (lidos do Registro pelo backend), para nomear as pastas pelo programa real.

import type { Installed } from './types';

interface Root { path: string; name: string; location: string }
let roots: Root[] = [];

/** Guarda as pastas de instalação. O caminho mais longo vem primeiro, para o programa mais específico vencer. */
export function setInstalled(list: Installed[]) {
  roots = list
    .filter((p): p is Installed & { location: string } => !!p.location)
    .map((p) => ({ path: p.location.toLowerCase(), name: p.name, location: p.location }))
    .sort((a, b) => b.path.length - a.path.length);
}

/** O programa instalado a que o caminho pertence (ou está dentro da pasta dele), se houver. */
export function programAt(path: string): Root | null {
  const p = path.toLowerCase();
  return roots.find((r) => p === r.path || p.startsWith(r.path + '\\')) ?? null;
}
