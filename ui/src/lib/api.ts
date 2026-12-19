// Única porta de entrada para o backend Rust (comandos Tauri e eventos).
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import type {
  Children, DupGroup, DupProgress, Forgotten, History, JunkHit, Overview, Places, Progress, Summary, TrashProgress,
  TrashResult,
} from './types';

export const api = {
  places: () => invoke<Places>('places'),
  scan: (path: string) => invoke<Summary>('scan', { path }),
  cancel: () => invoke<void>('cancel'),
  children: (id: number, limit = 300) => invoke<Children>('children', { id, limit }),
  overview: () => invoke<Overview>('overview'),
  junk: () => invoke<JunkHit[]>('junk'),
  forgotten: (days: number, minMb: number) => invoke<Forgotten[]>('forgotten', { days, minMb }),
  duplicates: (minMb: number) => invoke<DupGroup[]>('duplicates', { minMb }),
  moveToTrash: (ids: number[]) => invoke<TrashResult>('move_to_trash', { ids }),
  history: () => invoke<History>('history'),
  reveal: (id: number) => invoke<void>('reveal', { id }),
  pickFolder: () =>
    open({ directory: true, multiple: false, title: 'Escolha a pasta para analisar' }) as Promise<string | null>,
  onScanProgress: (fn: (p: Progress) => void) => listen<Progress>('scan-progress', (e) => fn(e.payload)),
  onTrashProgress: (fn: (p: TrashProgress) => void) => listen<TrashProgress>('trash-progress', (e) => fn(e.payload)),
  onDupesProgress: (fn: (p: DupProgress) => void) => listen<DupProgress>('dupes-progress', (e) => fn(e.payload)),
};
