<script lang="ts">
  import type { Snippet } from 'svelte';
  import { api } from '../lib/api';
  import { bytes } from '../lib/format';
  import { describe } from '../lib/describe';
  import { SAFETY } from '../lib/catalog';
  import { selection } from '../lib/state/selection.svelte';
  import { session } from '../lib/state/session.svelte';
  import { toast } from '../lib/state/toast.svelte';
  import type { Safety } from '../lib/types';
  import Tag from './Tag.svelte';
  import Who from './Who.svelte';
  import ZoneTag from './ZoneTag.svelte';
  import { zoneOf } from '../lib/folders';

  let { id, path, size, safety, meta = '', isDir, category, extra }: {
    id: number; path: string; size: number; safety?: Safety; meta?: string;
    isDir?: boolean; category?: string; extra?: Snippet;
  } = $props();

  const junk = $derived(session.junkById.get(id));
  const d = $derived(describe(path, { isDir, category, junk }));
  const selected = $derived(selection.has(id));
  const zone = $derived(zoneOf(path));

  function toggle(on: boolean) {
    selection.set({ id, name: d.name, path, size, safety, title: d.title }, on);
  }
</script>

<div class="grid grid-cols-[20px_minmax(0,1fr)_110px_90px_80px] items-center gap-2.5 px-3.5 py-2 text-[13px] hover:bg-panel2 {selected ? 'bg-accent/10' : ''}">
  <input type="checkbox" checked={selected} disabled={id === 0 || safety === 'sistema' || zone?.locked}
    title={zone?.locked ? zone.advice : safety === 'sistema' ? SAFETY.sistema.hint : 'Selecionar'}
    onchange={(e) => toggle(e.currentTarget.checked)} />
  <Who {d} {path}>
    {#snippet tags()}
      <ZoneTag {path} />
      {#if extra}{@render extra()}{/if}
      {#if junk?.caution}<Tag tone="revisar" title={junk.caution}>decisão sua</Tag>{/if}
    {/snippet}
  </Who>
  <span class="text-xs text-muted">{meta}</span>
  <span class="text-right tabular-nums">{bytes(size)}</span>
  <button class="btn-link" title="Abrir a pasta onde está, com o item marcado"
    onclick={() => api.reveal(id).catch((e) => toast.show(String(e)))}>Abrir local</button>
</div>
