<script lang="ts">
  import ItemList from '../../components/ItemList.svelte';
  import ItemRow from '../../components/ItemRow.svelte';
  import { api } from '../../lib/api';
  import { catBg } from '../../lib/catalog';
  import { age, bytes, num, pct } from '../../lib/format';
  import { session } from '../../lib/state/session.svelte';
  import { toast } from '../../lib/state/toast.svelte';
  import type { Category, Forgotten } from '../../lib/types';

  const AGES: [number, string][] = [[0, 'Qualquer data'], [30, 'Parado há 1 mês'], [180, 'Parado há 6 meses'], [365, 'Parado há 1 ano']];

  let category = $state<Category | null>(null);
  let query = $state('');
  let days = $state(0);
  let files = $state<Forgotten[] | null>(null);
  let search = $state<HTMLInputElement>();

  const ov = $derived(session.overview);
  const total = $derived(ov ? ov.categories.reduce((a, c) => a + c.size, 0) : 0);
  const filtered = $derived(category !== null || query.trim() !== '' || days > 0);

  // Uma limpeza zera a visão geral: busca de novo os totais.
  $effect(() => { if (!session.overview) session.loadOverview(); });

  // Refaz a lista quando um filtro muda ou depois de uma limpeza. A resposta antiga é descartada.
  $effect(() => {
    if (!ov) return;
    const args = [category, query, days] as const;
    let stale = false;
    const timer = setTimeout(() => {
      api.largest(...args)
        .then((r) => { if (!stale) files = r; })
        .catch((e) => toast.show(String(e)));
    }, args[1] ? 250 : 0);
    return () => { stale = true; clearTimeout(timer); };
  });

  function clear() {
    category = null;
    query = '';
    days = 0;
    search?.focus();
  }
</script>

{#if !ov}
  <div class="empty">Calculando…</div>
{:else}
  <!-- Altura travada na da aba: cada coluna rola por conta própria. -->
  <div class="grid min-h-0 flex-1 grid-cols-[1fr_1.3fr] grid-rows-[minmax(0,1fr)] gap-6">
    <div class="min-h-0 overflow-auto">
      <div class="group-title">Quanto ocupa cada tipo</div>
      {#each ov.categories as c (c.category)}
        {@const on = category === c.category}
        <button class="grid w-full grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)_72px] items-center gap-3 rounded-lg px-2 py-1.5 text-left hover:bg-panel2 {on ? 'bg-panel2 shadow-[inset_2px_0_var(--color-accent)]' : ''}"
          aria-pressed={on} title={on ? 'Mostrar todos os tipos' : `Mostrar só ${c.label}`}
          onclick={() => (category = on ? null : (c.category as Category))}>
          <span><span class="mr-2 inline-block size-2.5 rounded-[3px] {catBg(c.category)}"></span>{c.label}<span class="note"> · {num(c.files)}</span></span>
          <span class="block h-3 overflow-hidden rounded-full bg-panel2"><span class="block h-full rounded-full {catBg(c.category)}" style="width:{pct(c.size, total)}%"></span></span>
          <span class="text-right tabular-nums">{bytes(c.size)}</span>
        </button>
      {/each}
      <p class="note mt-2 px-2">Clique em um tipo para ver só os arquivos dele.</p>
    </div>

    <div class="flex min-h-0 flex-col gap-2">
      <div class="group-title">Maiores arquivos</div>
      <div class="flex flex-wrap items-center gap-2">
        <input bind:this={search} bind:value={query} type="search" placeholder="Buscar pelo nome ou extensão (.mp4)"
          aria-label="Buscar pelo nome ou extensão"
          class="min-w-[180px] flex-1 rounded-lg border border-line bg-panel2 px-3 py-1.5 placeholder:text-muted" />
        <select bind:value={category} aria-label="Tipo de arquivo">
          <option value={null}>Todos os tipos</option>
          {#each ov.categories as c}<option value={c.category}>{c.label}</option>{/each}
        </select>
        <select bind:value={days} aria-label="Data da última modificação">
          {#each AGES as [v, l]}<option value={v}>{l}</option>{/each}
        </select>
        {#if filtered}<button class="btn-link" onclick={clear}>Limpar filtros</button>{/if}
      </div>
      {#if files && !files.length}
        <div class="empty">Nenhum arquivo com esses filtros.</div>
      {:else if files}
        <!-- Lista nova a cada filtro: volta a rolagem para o topo. -->
        {#key files}
          <div class="box min-h-0 shrink overflow-auto">
            <ItemList items={files} initial={files.length}>
              {#snippet row(f)}
                <ItemRow id={f.id} path={f.path} size={f.size} isDir={false} category={f.category}
                  safety={session.junkById.get(f.id)?.safety} meta={age(f.modified)} />
              {/snippet}
            </ItemList>
          </div>
        {/key}
      {/if}
    </div>
  </div>
{/if}
