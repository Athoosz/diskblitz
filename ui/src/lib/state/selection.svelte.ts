import { zoneOf } from '../folders';
import { SvelteMap } from 'svelte/reactivity';
import type { Safety, Selected } from '../types';

/** Itens marcados para a Lixeira (qualquer aba). Itens do sistema nunca entram. */
class Selection {
  items = new SvelteMap<number, Selected>();

  get count() { return this.items.size; }
  get size() { let s = 0; for (const i of this.items.values()) s += i.size; return s; }
  get list() { return [...this.items.values()].sort((a, b) => b.size - a.size); }

  static can(id: number, safety?: Safety) { return id !== 0 && safety !== 'sistema'; }
  has(id: number) { return this.items.has(id); }

  set(entry: Selected, on: boolean) {
    if (!Selection.can(entry.id, entry.safety) || zoneOf(entry.path)?.locked) return;
    if (on) this.items.set(entry.id, entry); else this.items.delete(entry.id);
  }
  setMany(entries: Selected[], on = true) { for (const e of entries) this.set(e, on); }
  clear() { this.items.clear(); }
}
export const selection = new Selection();
