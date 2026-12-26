<script lang="ts">
  import { catBg, CATEGORY_LABEL } from '../../lib/catalog';
  import { age, bytes, num, pct } from '../../lib/format';
  import { session } from '../../lib/state/session.svelte';
  import { squarify } from '../../lib/treemap';
  import Tag from '../../components/Tag.svelte';
  import { api } from '../../lib/api';
  import { KIND, zoneOf, type Kind } from '../../lib/folders';
  import { toast } from '../../lib/state/toast.svelte';
  import type { Item } from '../../lib/types';

  let { items: all }: { items: Item[] } = $props();
  const view = $derived(session.view!);
  let w = $state(0), h = $state(0);
  let hover = $state<{ it: Item; x: number; y: number } | null>(null);

  const cells = $derived.by(() => {
    // O mapa precisa dos maiores primeiro, qualquer que seja a ordem da lista.
    const items = all.filter((i) => i.size > 0).sort((a, b) => b.size - a.size).slice(0, 160);
    return squarify(items.map((i) => i.size), { x: 0, y: 0, w, h }).map((r, k) => ({ r, it: items[k] }));
  });

  function open(it: Item) {
    if (it.is_dir && !it.link) session.openDir(it.id);
    else document.getElementById(`row-${it.id}`)?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  }
  const junk = (id: number) => session.junkById.get(id);

  const base = $derived(view.path.replace(/\\?$/, '\\'));
  const zone = (it: Item) => zoneOf(base + it.name);
  // Pastas ganham a cor do que são (Windows, programas, jogos...); arquivos, a cor do tipo.
  const color = (it: Item) => {
    const z = it.is_dir ? zone(it) : null;
    return z ? KIND[z.kind].bg : catBg(it.category);
  };
  const legend = $derived([...new Set(cells.map(({ it }) => (it.is_dir ? zone(it)?.kind : undefined)).filter(Boolean))] as Kind[]);

  function explorer(e: MouseEvent, it: Item) {
    e.preventDefault();
    hover = null;
    api.openFolder(it.id).catch((err) => toast.show(String(err)));
  }
</script>

<div class="flex min-h-0 flex-col gap-1.5">
<div class="relative min-h-0 flex-1 overflow-hidden rounded-xl border border-line bg-panel" bind:clientWidth={w} bind:clientHeight={h}>
  {#each cells as { r, it } (it.id)}
    {@const big = r.w > 70 && r.h > 34}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="absolute cursor-pointer overflow-hidden rounded border border-bg px-1.5 py-1 text-white hover:z-[2] hover:brightness-110 {color(it)}"
      class:junk-cell={junk(it.id)}
      style="left:{r.x}px;top:{r.y}px;width:{r.w}px;height:{r.h}px"
      onclick={() => open(it)}
      oncontextmenu={(e) => explorer(e, it)}
      onmousemove={(e) => (hover = { it, x: e.clientX, y: e.clientY })}
      onmouseleave={() => (hover = null)}>
      {#if big}<div class="truncate text-[12.5px] font-semibold [text-shadow:0_1px_2px_#0008]">{it.name}</div>{/if}
      {#if big && r.h > 48}<div class="text-[11.5px] opacity-90 [text-shadow:0_1px_2px_#0008]">{bytes(it.size)}</div>{/if}
      {#if big && r.h > 66 && zone(it)?.warn}<div class="truncate text-[11.5px] font-semibold [text-shadow:0_1px_2px_#000a]">{zone(it)?.warn}</div>{/if}
    </div>
  {:else}
    <div class="empty">Nada ocupa espaço aqui.</div>
  {/each}
</div>
<div class="flex flex-wrap items-center gap-x-3.5 gap-y-1 text-[12px] text-muted">
  {#each legend as k}<span><span class="mr-1 inline-block size-2.5 rounded-[3px] {KIND[k].bg}"></span>{KIND[k].label}</span>{/each}
  <span class="ml-auto">Clique para entrar · botão direito abre no Explorer</span>
</div>
</div>

{#if hover}
  {@const { it } = hover}
  {@const j = junk(it.id)}
  <div class="pointer-events-none fixed z-[70] max-w-[380px] rounded-lg border border-line bg-[#0b0e13]/95 px-2.5 py-2 text-[12.5px]"
    style="left:{Math.min(hover.x + 14, innerWidth - 400)}px;top:{Math.min(hover.y + 14, innerHeight - 140)}px">
    <div class="break-all font-semibold">{it.name}</div>
    <div class="text-muted">{bytes(it.size)} · {pct(it.size, view.size).toFixed(1)}% desta pasta</div>
    <div class="text-muted">
      {it.is_dir ? `${num(it.files)} arquivos · última mudança ${age(it.modified)}` : `${CATEGORY_LABEL[it.category] ?? 'Arquivo'} · modificado ${age(it.modified)}`}
    </div>
    {#if zone(it)}<div class="mt-1.5">{zone(it)?.advice}</div>{/if}
    {#if j}<div class="mt-1.5"><Tag safety={j.safety} /> {j.what}</div>{/if}
    {#if it.is_dir}<div class="mt-1 text-muted">Clique para entrar</div>{/if}
  </div>
{/if}

<style>
  .junk-cell {
    background-image: repeating-linear-gradient(135deg, #0000 0 8px, #ffffff22 8px 14px);
    outline: 2px dashed #fff9;
    outline-offset: -4px;
  }
</style>
