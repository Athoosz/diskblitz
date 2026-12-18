<script lang="ts">
  import { catBg, CATEGORY_LABEL } from '../../lib/catalog';
  import { age, bytes, num, pct } from '../../lib/format';
  import { session } from '../../lib/state/session.svelte';
  import { squarify } from '../../lib/treemap';
  import Tag from '../../components/Tag.svelte';
  import type { Item } from '../../lib/types';

  const view = $derived(session.view!);
  let w = $state(0), h = $state(0);
  let hover = $state<{ it: Item; x: number; y: number } | null>(null);

  const cells = $derived.by(() => {
    const items = view.items.filter((i) => i.size > 0).slice(0, 160);
    return squarify(items.map((i) => i.size), { x: 0, y: 0, w, h }).map((r, k) => ({ r, it: items[k] }));
  });

  function open(it: Item) {
    if (it.is_dir && !it.link) session.openDir(it.id);
    else document.getElementById(`row-${it.id}`)?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  }
  const junk = (id: number) => session.junkById.get(id);
</script>

<div class="relative overflow-hidden rounded-xl border border-line bg-panel" bind:clientWidth={w} bind:clientHeight={h}>
  {#each cells as { r, it } (it.id)}
    {@const big = r.w > 70 && r.h > 34}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="absolute cursor-pointer overflow-hidden rounded border border-bg px-1.5 py-1 text-white hover:z-[2] hover:brightness-110 {catBg(it.category)}"
      class:junk-cell={junk(it.id)}
      style="left:{r.x}px;top:{r.y}px;width:{r.w}px;height:{r.h}px"
      onclick={() => open(it)}
      onmousemove={(e) => (hover = { it, x: e.clientX, y: e.clientY })}
      onmouseleave={() => (hover = null)}>
      {#if big}<div class="truncate text-[12.5px] font-semibold [text-shadow:0_1px_2px_#0008]">{it.name}</div>{/if}
      {#if big && r.h > 48}<div class="text-[11.5px] opacity-90 [text-shadow:0_1px_2px_#0008]">{bytes(it.size)}</div>{/if}
    </div>
  {:else}
    <div class="empty">Nada ocupa espaço aqui.</div>
  {/each}
</div>

{#if hover}
  {@const { it } = hover}
  {@const j = junk(it.id)}
  <div class="pointer-events-none fixed z-[70] max-w-[380px] rounded-lg border border-line bg-[#0b0e13]/95 px-2.5 py-2 text-[12.5px]"
    style="left:{Math.min(hover.x + 14, innerWidth - 400)}px;top:{Math.min(hover.y + 14, innerHeight - 140)}px">
    <div class="break-all font-semibold">{it.is_dir ? '📁 ' : ''}{it.name}</div>
    <div class="text-muted">{bytes(it.size)} · {pct(it.size, view.size).toFixed(1)}% desta pasta</div>
    <div class="text-muted">
      {it.is_dir ? `${num(it.files)} arquivos · última mudança ${age(it.modified)}` : `${CATEGORY_LABEL[it.category] ?? 'Arquivo'} · modificado ${age(it.modified)}`}
    </div>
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
