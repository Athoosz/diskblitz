<script lang="ts">
  import FilterBar from '../../components/FilterBar.svelte';
  import { applyFilter, isFiltering, noFilter } from '../../lib/listFilter';
  import ItemList from '../../components/ItemList.svelte';
  import ItemRow from '../../components/ItemRow.svelte';
  import Tag from '../../components/Tag.svelte';
  import { age, num } from '../../lib/format';
  import { session } from '../../lib/state/session.svelte';

  const DAYS: [number, string][] = [[180, '6 meses'], [365, '1 ano'], [730, '2 anos'], [1095, '3 anos']];
  const SIZES: [number, string][] = [[50, '50 MB'], [100, '100 MB'], [500, '500 MB'], [1024, '1 GB']];

  let filter = $state(noFilter());
  const list = $derived(applyFilter(session.forgotten, filter, (f) => `${f.name} ${f.path}`, (f) => f.size));

  // Trocar um filtro busca de novo no backend.
  const reload = () => session.refreshForgotten();
</script>

<div class="toolbar">
  <span>Sem mudanças há mais de</span>
  <select bind:value={session.fDays} onchange={reload}>
    {#each DAYS as [v, l]}<option value={v}>{l}</option>{/each}
  </select>
  <span>e maiores que</span>
  <select bind:value={session.fMin} onchange={reload}>
    {#each SIZES as [v, l]}<option value={v}>{l}</option>{/each}
  </select>
  <span class="note">Pastas inteiras paradas aparecem como um item só. Baseado na data de modificação.</span>
</div>

<div class="mb-2.5"><FilterBar bind:filter label="Filtrar por nome ou pasta" /></div>

{#if !session.forgotten.length}
  <div class="empty">Nada esquecido com esses filtros.</div>
{:else if !list.length}
  <div class="empty">{isFiltering(filter) ? 'Nada com esse filtro.' : 'Nada esquecido.'}</div>
{:else}
  <div class="box">
    <ItemList items={list} initial={list.length}>
      {#snippet row(f)}
        <ItemRow id={f.id} path={f.path} size={f.size} isDir={f.is_dir} category={f.category}
          safety={session.junkById.get(f.id)?.safety ?? 'revisar'} meta="modificado {age(f.modified)}">
          {#snippet extra()}{#if f.is_dir}<Tag tone="info">pasta inteira · {num(f.files)} arq.</Tag>{/if}{/snippet}
        </ItemRow>
      {/snippet}
    </ItemList>
  </div>
{/if}
