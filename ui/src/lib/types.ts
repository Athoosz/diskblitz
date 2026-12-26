// Formatos que o backend (src-tauri/src/commands e analysis) devolve.

export type Safety = 'seguro' | 'revisar' | 'sistema';
export type Category =
  | 'folder' | 'video' | 'image' | 'audio' | 'doc' | 'archive' | 'app' | 'code' | 'game' | 'other';

export interface Installed { name: string; location: string | null; size: number }
export interface Drive { path: string; total: number; free: number }
export interface Place { label: string; path: string }
export interface Places { drives: Drive[]; places: Place[] }

export interface Progress {
  files: number; dirs: number; bytes: number; denied: number; estimated: number; current: string;
}
export interface Summary {
  root: string; size: number; files: number; dirs: number; errors: number;
  elapsed_ms: number; drive_total: number; drive_free: number;
}

export interface Item {
  id: number; name: string; size: number; files: number; modified: number;
  is_dir: boolean; category: Category; cloud: boolean; link: boolean; denied: boolean;
}
export interface Crumb { id: number; name: string }
export interface Children {
  id: number; path: string; size: number; files: number;
  crumbs: Crumb[]; items: Item[]; rest_count: number; rest_size: number;
}

export interface JunkHit {
  id: number; path: string; size: number; files: number; modified: number; is_dir: boolean;
  rule_id: string; group: string; rule_name: string; what: string;
  safety: Safety; restore: string; caution: string | null;
}
export interface Forgotten {
  id: number; path: string; name: string; size: number; files: number; modified: number;
  is_dir: boolean; category: Category;
}
export interface CategoryTotal { category: Category; label: string; size: number; files: number }
export interface Overview { categories: CategoryTotal[]; largest: Forgotten[] }

export interface DupFile { id: number; path: string; modified: number }
export interface DupGroup { size: number; wasted: number; files: DupFile[] }
export interface DupProgress { stage: string; done: number; total: number }

export interface Failure { path: string; reason: string }
export interface TrashResult { freed: number; moved: number[]; failed: Failure[]; skipped: number }

/** Item marcado para ir à Lixeira. */
export interface Selected {
  id: number; name: string; path: string; size: number; safety?: Safety; title?: string;
}
export interface TrashProgress { done: number; current: string }
export interface HistoryEntry { when: number; freed: number; items: number }
export interface History { total_freed: number; runs: number; last: HistoryEntry | null }
