<script lang="ts">
  import { untrack } from 'svelte';
  import { bytes, num } from '../../lib/format';
  import { session } from '../../lib/state/session.svelte';
  import { api } from '../../lib/api';
  import { toast } from '../../lib/state/toast.svelte';
  import Icon from '../../components/Icon.svelte';
  import FilterBar from '../../components/FilterBar.svelte';
  import { applyFilter, isFiltering, noFilter } from '../../lib/listFilter';
  import FileList from './FileList.svelte';
  import Treemap from './Treemap.svelte';

  const view = $derived(session.view!);
  let filter = $state(noFilter());
  // Outra pasta: o nome procurado não vale mais (ordem e tamanho continuam).
  $effect(() => { view.id; untrack(() => (filter.query = '')); });
  const items = $derived(applyFilter(view.items, filter, (i) => i.name, (i) => i.size));

  // Backspace volta uma pasta.
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Backspace' && session.tab === 'explore' && view.crumbs.length > 1) {
      session.openDir(view.crumbs[view.crumbs.length - 2].id);
    }
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="flex min-h-0 flex-1 flex-col !shrink">
  <div class="flex flex-wrap items-center gap-0.5 py-2 text-[13px]">
    {#each view.crumbs as c, i (c.id)}
      {#if i}<span class="text-line">›</span>{/if}
      <button class="rounded-lg px-2 py-0.5 hover:bg-panel2 hover:text-fg {i === view.crumbs.length - 1 ? 'font-semibold text-fg' : 'text-muted'}"
        onclick={() => session.openDir(c.id)}>{#if i === 0}<Icon name="drive" class="mr-1 size-3.5" />{/if}{c.name}</button>
    {/each}
    <span class="note ml-2.5">{bytes(view.size)} · {num(view.files)} arquivos</span>
    <button class="btn-secondary ml-auto !py-1" onclick={() => api.openFolder(view.id).catch((e) => toast.show(String(e)))}>
      <Icon name="folder" class="mr-1 size-3.5" />Abrir esta pasta</button>
  </div>
  <div class="mb-2"><FilterBar bind:filter label="Filtrar nesta pasta pelo nome" /></div>
  {#if isFiltering(filter)}
    <p class="note mb-2">{num(items.length)} de {num(view.items.length)} itens{view.rest_count ? ' (a busca vale para os maiores desta pasta)' : ''}</p>
  {/if}
  <div class="grid min-h-0 flex-1 grid-cols-[minmax(0,1.25fr)_minmax(380px,1fr)] gap-3">
    <Treemap {items} />
    <FileList {items} filtered={isFiltering(filter)} />
  </div>
</div>
