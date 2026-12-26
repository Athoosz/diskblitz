// Estado da análise atual (um só lugar): o que foi analisado e o que cada aba já carregou.
import { api } from '../api';
import { saveLastScan, summarize } from '../lastScan';
import { setInstalled } from '../installed';
import type { Children, DupGroup, Forgotten, JunkHit, Overview, Progress, Summary, TrashResult } from '../types';
import { selection } from './selection.svelte';
import { toast } from './toast.svelte';

export type Screen = 'home' | 'scan' | 'results';
export type Tab = 'explore' | 'junk' | 'dupes' | 'forgotten' | 'types';

class Session {
  screen = $state<Screen>('home');
  tab = $state<Tab>('explore');

  summary = $state<Summary | null>(null);
  freed = $state(0);

  /** Pasta aberta na aba Explorar e sua listagem. */
  dir = $state(0);
  view = $state<Children | null>(null);

  junk = $state<JunkHit[] | null>(null);
  forgotten = $state<Forgotten[]>([]);
  fDays = $state(365);
  fMin = $state(100);
  overview = $state<Overview | null>(null);

  dupes = $state<DupGroup[] | null>(null);
  dupesMin = $state(10);
  dupesBusy = $state(false);

  /** Progresso da varredura em andamento. */
  progress = $state<Progress | null>(null);
  scanPath = $state('');
  scanStartedAt = $state(0);

  junkById = $derived(new Map((this.junk ?? []).map((j) => [j.id, j])));

  // ---- navegação entre telas
  goHome() {
    this.screen = 'home';
    selection.clear();
  }

  async startScan(path: string) {
    this.screen = 'scan';
    this.scanPath = path;
    this.progress = null;
    // Os nomes dos programas valem para a análise toda; lê uma vez, sem travar a varredura.
    api.installed().then(setInstalled).catch(() => setInstalled([]));
    this.scanStartedAt = performance.now();
    const unlisten = await api.onScanProgress((p) => (this.progress = p));
    try {
      this.summary = await api.scan(path);
      await this.loadResults();
    } catch (e) {
      toast.show(String(e));
      this.goHome();
    } finally {
      unlisten();
    }
  }

  private async loadResults() {
    Object.assign(this, { dir: 0, freed: 0, dupes: null, overview: null, tab: 'explore' as Tab });
    selection.clear();
    await Promise.all([this.refreshJunk(), this.refreshForgotten()]);
    await this.openDir(0);
    this.remember();
    this.screen = 'results';
  }

  /** Guarda o resumo para a tela inicial. */
  private remember() {
    if (!this.summary) return;
    const forgotten = this.forgotten.reduce((a, f) => a + f.size, 0);
    saveLastScan(summarize(this.summary, this.junk ?? [], forgotten));
  }

  // ---- dados de cada aba
  async openDir(id: number) {
    this.view = await api.children(id);
    this.dir = this.view.id;
  }
  async refreshJunk() { this.junk = await api.junk(); }
  async refreshForgotten() { this.forgotten = await api.forgotten(this.fDays, this.fMin); }
  async loadOverview() { this.overview ??= await api.overview(); }

  async searchDupes() {
    if (this.dupesBusy) return;
    this.dupesBusy = true;
    this.dupes = null;
    try {
      this.dupes = await api.duplicates(this.dupesMin);
    } catch (e) {
      toast.show(String(e));
    } finally {
      this.dupesBusy = false;
    }
  }

  /** Atualiza tudo depois de mover itens para a Lixeira. */
  async afterTrash(r: TrashResult, fmtFreed: string) {
    selection.clear();
    this.freed += r.freed;
    if (this.summary) {
      this.summary.size -= r.freed;
      this.summary.drive_free += r.freed;
    }
    this.overview = null;
    if (this.dupes) {
      const gone = new Set(r.moved);
      this.dupes = this.dupes
        .map((g) => ({ ...g, files: g.files.filter((f) => !gone.has(f.id)) }))
        .filter((g) => g.files.length > 1)
        .map((g) => ({ ...g, wasted: g.size * (g.files.length - 1) }));
    }
    await Promise.all([this.refreshJunk(), this.refreshForgotten()]);
    await this.openDir(this.dir);
    this.remember();
    if (r.freed) toast.show(`${fmtFreed} liberados. Se precisar, restaure pela Lixeira.`);
  }
}

export const session = new Session();
