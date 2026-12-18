<script lang="ts">
  import { onMount } from 'svelte';
  import ItemList from '../../components/ItemList.svelte';
  import ItemRow from '../../components/ItemRow.svelte';
  import { catBg } from '../../lib/catalog';
  import { age, bytes, num, pct } from '../../lib/format';
  import { session } from '../../lib/state/session.svelte';

  onMount(() => { session.loadOverview(); });
  const ov = $derived(session.overview);
  const total = $derived(ov ? ov.categories.reduce((a, c) => a + c.size, 0) : 0);
</script>

{#if !ov}
  <div class="empty">Calculando…</div>
{:else}
  <div class="grid grid-cols-[1fr_1.3fr] gap-6">
    <div>
      <div class="group-title">Quanto ocupa cada tipo</div>
      {#each ov.categories as c (c.category)}
        <div class="grid grid-cols-[220px_1fr_100px] items-center gap-3 py-1.5">
          <span><span class="mr-2 inline-block size-2.5 rounded-[3px] {catBg(c.category)}"></span>{c.label}<span class="note"> · {num(c.files)}</span></span>
          <div class="h-3 overflow-hidden rounded-full bg-panel2"><span class="block h-full rounded-full {catBg(c.category)}" style="width:{pct(c.size, total)}%"></span></div>
          <span class="text-right tabular-nums">{bytes(c.size)}</span>
        </div>
      {/each}
    </div>
    <div>
      <div class="group-title">Maiores arquivos</div>
      <div class="box">
        <ItemList items={ov.largest} initial={ov.largest.length}>
          {#snippet row(f)}
            <ItemRow id={f.id} path={f.path} size={f.size} isDir={false} category={f.category}
              safety={session.junkById.get(f.id)?.safety} meta={age(f.modified)} />
          {/snippet}
        </ItemList>
      </div>
    </div>
  </div>
{/if}
