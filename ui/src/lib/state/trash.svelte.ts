import { api } from '../api';
import { bytes } from '../format';
import type { TrashProgress, TrashResult } from '../types';
import { selection } from './selection.svelte';
import { session } from './session.svelte';
import { toast } from './toast.svelte';

type Phase = 'closed' | 'confirm' | 'failures';

/** Fluxo "revisar → mover para a Lixeira → mostrar o que foi pulado". */
class TrashFlow {
  phase = $state<Phase>('closed');
  busy = $state(false);
  result = $state<TrashResult | null>(null);
  progress = $state<TrashProgress | null>(null);

  get open() { return this.phase !== 'closed'; }
  set open(v: boolean) { if (!v) this.phase = 'closed'; }

  review() { this.result = null; this.phase = 'confirm'; }
  close() { this.phase = 'closed'; }

  async run() {
    this.busy = true;
    this.progress = null;
    const stop = await api.onTrashProgress((p) => (this.progress = p));
    try {
      const r = await api.moveToTrash(selection.list.map((i) => i.id));
      this.result = r;
      await session.afterTrash(r, bytes(r.freed));
      this.phase = r.skipped ? 'failures' : 'closed';
    } catch (e) {
      toast.show(String(e));
      this.phase = 'closed';
    } finally {
      stop();
      this.progress = null;
      this.busy = false;
    }
  }
}
export const trash = new TrashFlow();
