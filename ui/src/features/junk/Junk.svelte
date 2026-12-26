<script lang="ts">
  import FilterBar from '../../components/FilterBar.svelte';
  import { applyFilter, isFiltering, noFilter } from '../../lib/listFilter';
  import Icon from '../../components/Icon.svelte';
  import ItemList from '../../components/ItemList.svelte';
  import ItemRow from '../../components/ItemRow.svelte';
  import Tag from '../../components/Tag.svelte';
  import { SAFETY } from '../../lib/catalog';
  import { describe } from '../../lib/describe';
  import { age, bytes, lastPart, num } from '../../lib/format';
  import { selection } from '../../lib/state/selection.svelte';
  import { session } from '../../lib/state/session.svelte';
  import type { JunkHit, Safety, Selected } from '../../lib/types';

  let filter = $state(noFilter());
  const all = $derived(session.junk ?? []);
  // Tudo abaixo (inclusive "Selecionar tudo") vale só para o que o filtro mostra.
  const junk = $derived(applyFilter(all, filter, (j) => `${j.rule_name} ${j.path}`, (j) => j.size));

  interface RuleGroup { rule: JunkHit; hits: JunkHit[]; total: number }
  // Agrupa por regra e as regras por grupo (Desenvolvimento, Caches...), maiores primeiro.
  const groups = $derived.by(() => {
    const byRule = new Map<string, RuleGroup>();
    for (const j of junk) {
      const g = byRule.get(j.rule_id) ?? { rule: j, hits: [], total: 0 };
      g.hits.push(j);
      g.total += j.size;
      byRule.set(j.rule_id, g);
    }
    const byGroup = new Map<string, RuleGroup[]>();
    const byName = filter.sort === 'name';
    for (const g of [...byRule.values()].sort((a, b) => (byName ? a.rule.rule_name.localeCompare(b.rule.rule_name, 'pt-BR') : b.total - a.total))) {
      byGroup.set(g.rule.group, [...(byGroup.get(g.rule.group) ?? []), g]);
    }
    return [...byGroup];
  });
  const safeHits = $derived(junk.filter((j) => j.safety === 'seguro'));

  const entry = (j: JunkHit): Selected => ({
    id: j.id, name: lastPart(j.path), path: j.path, size: j.size, safety: j.safety,
    title: describe(j.path, { junk: j }).title,
  });
</script>

{#if !session.junk}
  <div class="empty">Carregando…</div>
{:else if !all.length}
  <div class="empty">Nenhum lixo conhecido encontrado nesta pasta.</div>
{:else}
  <div class="toolbar">
    <button class="btn-primary" disabled={!safeHits.length} onclick={() => selection.setMany(safeHits.map(entry))}>
      Selecionar tudo que é Seguro ({bytes(safeHits.reduce((a, j) => a + j.size, 0))})
    </button>
  </div>
  <div class="mb-2.5"><FilterBar bind:filter label="Filtrar por nome, tipo de lixo ou pasta" /></div>
  {#if !junk.length}<div class="empty">Nada com esse filtro.</div>{/if}
  <details class="rounded-[10px] border border-line bg-panel px-3 py-2 text-[13px]">
    <summary class="cursor-pointer text-muted hover:text-fg">Como decidimos o que é lixo, e o que significam os selos</summary>
    <p class="mt-2 max-w-[75ch]">Reconhecemos caches, builds e temporários pelo nome e pelo contexto
      (ex.: <code>target</code> só com <code>Cargo.toml</code> ao lado). Em alguns itens marcados como Revisar
      (emuladores Android, backups <code>.dmp</code>) há dados que se perdem: leia o aviso.</p>
    <ul class="mt-2 flex flex-col gap-1 text-muted">
      {#each Object.keys(SAFETY) as k}<li><Tag safety={k as Safety} /> {SAFETY[k as Safety].hint}</li>{/each}
    </ul>
  </details>

  {#each groups as [group, rules] (group)}
    <div class="group-title">{group}</div>
    {#each rules as { rule: r, hits, total } (r.rule_id)}
      {@const entries = hits.map(entry)}
      <div class="box">
        <div class="flex items-start gap-3 px-3.5 py-3">
          {#if r.safety === 'sistema'}<span class="w-4"></span>
          {:else}
            <input type="checkbox" title="Selecionar todos deste tipo"
              checked={entries.every((e) => selection.has(e.id))}
              onchange={(e) => selection.setMany(entries, e.currentTarget.checked)} />
          {/if}
          <div class="min-w-0 flex-1">
            <h4 class="mb-0.5 text-[14.5px] font-semibold">{r.rule_name} <Tag safety={r.safety} /></h4>
            <div class="text-[13px] text-muted">{r.what}</div>
            <div class="mt-1 text-[12.5px] text-muted">{r.safety === 'sistema' ? 'Como liberar: ' : 'Se precisar de volta: '}{r.restore}</div>
            {#if r.caution}<div class="callout-warn"><b><Icon name="alert" class="mr-1 size-3.5 text-warn" />A decisão é sua.</b> {r.caution}</div>{/if}
          </div>
          <div class="whitespace-nowrap text-right text-lg font-semibold tabular-nums">
            {bytes(total)}
            <small class="block text-xs font-normal text-muted">{num(hits.length)} {hits.length === 1 ? 'local' : 'locais'}</small>
          </div>
        </div>
        <ItemList items={hits}>
          {#snippet row(j)}
            <ItemRow id={j.id} path={j.path} size={j.size} safety={j.safety} isDir={j.is_dir}
              meta={j.is_dir ? `${num(j.files)} arq. · ${age(j.modified)}` : age(j.modified)} />
          {/snippet}
        </ItemList>
      </div>
    {/each}
  {/each}
{/if}
