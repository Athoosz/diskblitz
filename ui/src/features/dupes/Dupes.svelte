<script lang="ts">
  import { onMount } from 'svelte';
  import FilterBar from '../../components/FilterBar.svelte';
  import { applyFilter, isFiltering, noFilter } from '../../lib/listFilter';
  import ItemList from '../../components/ItemList.svelte';
  import ItemRow from '../../components/ItemRow.svelte';
  import ProgressBar from '../../components/ProgressBar.svelte';
  import Spinner from '../../components/Spinner.svelte';
  import Tag from '../../components/Tag.svelte';
  import { api } from '../../lib/api';
  import { describe } from '../../lib/describe';
  import { canBulkSelect } from '../../lib/dupes';
  import { bytes, date, lastPart, num } from '../../lib/format';
  import { selection } from '../../lib/state/selection.svelte';
  import { session } from '../../lib/state/session.svelte';
  import type { DupProgress } from '../../lib/types';

  const MAX_GROUPS = 300;
  let progress = $state<DupProgress | null>(null);

  // Só escuta o progresso enquanto a aba está aberta.
  onMount(() => {
    const un = api.onDupesProgress((p) => (progress = p));
    return () => { un.then((f) => f()); };
  });

  let filter = $state(noFilter());
  const found = $derived(session.dupes ?? []);
  // A seleção em massa vale só para os grupos que o filtro mostra.
  const groups = $derived(applyFilter(found, filter,
    (g) => `${lastPart(g.files[0].path)} ${g.files.map((f) => f.path).join(' ')}`, (g) => g.wasted));
  const wasted = $derived(groups.reduce((a, g) => a + g.wasted, 0));
  // Todas as cópias exceto a mais recente, só dos grupos que aparecem na tela.
  const allExtras = $derived(groups.slice(0, MAX_GROUPS).flatMap((g) =>
    g.files.slice(1).map((f) => ({ file: f, size: g.size }))));
  const extras = $derived(allExtras.filter((e) => canBulkSelect(e.file.path)).map(({ file: f, size }) => ({
    id: f.id, name: lastPart(f.path), path: f.path, size, safety: 'revisar' as const,
    title: describe(f.path, { isDir: false }).title,
  })));
  const skippedExtras = $derived(allExtras.length - extras.length);
  // A cada busca nova, começa do zero (sem sobras da anterior).
  $effect(() => { if (session.dupesBusy) progress = null; });
  const percent = $derived(progress && progress.total > 0 ? Math.min(100, (progress.done / progress.total) * 100) : null);
  const step = $derived(progress ? (progress.stage.includes('início') ? 1 : 2) : 0);
  const status = $derived(progress
    ? `Etapa ${step} de 2 · ${progress.stage}: ${num(progress.done)} de ${num(progress.total)}${percent != null ? ` (${Math.floor(percent)}%)` : ''}`
    : 'Preparando: agrupando arquivos pelo tamanho…');
</script>

<div class="toolbar">
  <span>Arquivos a partir de</span>
  <select aria-label="Tamanho mínimo dos arquivos" disabled={session.dupesBusy} bind:value={session.dupesMin}>
    {#each [1, 10, 50, 100, 500] as v}<option value={v}>{v} MB</option>{/each}
  </select>
  <button class="btn-primary" disabled={session.dupesBusy} onclick={() => session.searchDupes()}>
    {session.dupes ? 'Procurar de novo' : 'Procurar duplicatas'}
  </button>
  <span class="note">Compara o conteúdo (não só o nome): primeiro o tamanho, depois o início do arquivo e por fim o arquivo inteiro.</span>
</div>

{#if session.dupesBusy}
  <div class="empty">
    <Spinner />
    <div class="mb-2.5"><ProgressBar value={percent} label="Progresso da busca de duplicatas" /></div>
    <div class="note" role="status" aria-live="polite">{status}</div>
    <button class="btn-secondary mt-3" onclick={() => api.cancel()}>Cancelar</button>
  </div>
{:else if !session.dupes}
  <div class="empty">Clique em “Procurar duplicatas” para começar.</div>
{:else if !found.length}
  <div class="empty">Nenhuma duplicata encontrada.</div>
{:else}
  <div class="mb-2.5"><FilterBar bind:filter label="Filtrar por nome ou pasta" /></div>
  {#if !groups.length}<div class="empty">Nada com esse filtro.</div>{/if}
  <div class="toolbar">
    <b>{num(groups.length)} grupos · {bytes(wasted)} em cópias extras</b>
    <button class="btn-secondary" disabled={!extras.length} onclick={() => selection.setMany(extras)}>
      Selecionar cópias extras de arquivos pessoais ({num(extras.length)})
    </button>
  </div>
  {#if skippedExtras > 0}
    <div class="note mb-3">
      {num(skippedExtras)} {skippedExtras === 1 ? 'cópia ficou' : 'cópias ficaram'} de fora da seleção em massa por parecer parte de programa,
      jogo ou projeto, que pode precisar de todas. Para incluir, marque na lista se tiver certeza.
    </div>
  {/if}
  {#each groups.slice(0, MAX_GROUPS) as g (g.files[0].id)}
    <div class="box">
      <div class="flex items-start gap-3 px-3.5 py-3">
        <div class="min-w-0 flex-1">
          <h4 class="mb-0.5 text-[14.5px] font-semibold">{g.files.length} cópias de “{lastPart(g.files[0].path)}”</h4>
          <div class="text-[13px] text-muted">{bytes(g.size)} cada</div>
        </div>
        <div class="whitespace-nowrap text-right text-lg font-semibold tabular-nums">
          {bytes(g.wasted)}<small class="block text-xs font-normal text-muted">desperdiçados</small>
        </div>
      </div>
      <ItemList items={g.files} initial={g.files.length}>
        {#snippet row(f)}
          <ItemRow id={f.id} path={f.path} size={g.size} safety="revisar" meta={date(f.modified)} isDir={false}>
            {#snippet extra()}{#if f === g.files[0]}<Tag safety="seguro">mais recente</Tag>{/if}{/snippet}
          </ItemRow>
        {/snippet}
      </ItemList>
    </div>
  {/each}
  {#if groups.length > MAX_GROUPS}
    <div class="note">Mostrando os {MAX_GROUPS} maiores grupos de {num(groups.length)}.</div>
  {/if}
{/if}
