import { api } from '../api';
import { bytes } from '../format';
import type { TrashResult } from '../types';
import { selection } from './selection.svelte';
import { session } from './session.svelte';
import { toast } from './toast.svelte';

type Phase = 'closed' | 'confirm' | 'failures';

/** Fluxo "revisar → mover para a Lixeira → mostrar o que foi pulado". */
class TrashFlow {
  phase = $state<Phase>('closed');
  busy = $state(false);
  result = $state<TrashResult | null>(null);

  get open() { return this.phase !== 'closed'; }
  set open(v: boolean) { if (!v) this.phase = 'closed'; }

  review() { this.result = null; this.phase = 'confirm'; }
  close() { this.phase = 'closed'; }

  async run() {
    this.busy = true;
    try {
      const r = await api.moveToTrash(selection.list.map((i) => i.id));
      this.result = r;
      await session.afterTrash(r, bytes(r.freed));
      this.phase = r.skipped ? 'failures' : 'closed';
    } catch (e) {
      toast.show(String(e));
      this.phase = 'closed';
    } finally {
      this.busy = false;
    }
  }
}
export const trash = new TrashFlow();
