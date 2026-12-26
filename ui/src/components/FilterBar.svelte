<script lang="ts">
  import { isFiltering, noFilter, type ListFilter } from '../lib/listFilter';

  let { filter = $bindable(), sizes = true, label = 'Filtrar pelo nome' }: {
    filter: ListFilter; sizes?: boolean; label?: string;
  } = $props();

  const SIZES: [number, string][] = [[0, 'Qualquer tamanho'], [10, '10 MB ou mais'], [100, '100 MB ou mais'], [1024, '1 GB ou mais'], [10240, '10 GB ou mais']];
</script>

<div class="flex flex-wrap items-center gap-2 text-[13px]">
  <input type="search" bind:value={filter.query} placeholder={label} aria-label={label}
    class="min-w-[160px] flex-1 rounded-lg border border-line bg-panel2 px-3 py-1.5 placeholder:text-muted" />
  {#if sizes}
    <select bind:value={filter.minMb} aria-label="Tamanho mínimo">
      {#each SIZES as [v, l]}<option value={v}>{l}</option>{/each}
    </select>
  {/if}
  <select bind:value={filter.sort} aria-label="Ordenar por">
    <option value="size">Maiores primeiro</option>
    <option value="name">Nome (A–Z)</option>
  </select>
  {#if isFiltering(filter)}
    <button class="btn-link" onclick={() => (filter = { ...noFilter(), sort: filter.sort })}>Limpar filtro</button>
  {/if}
</div>
