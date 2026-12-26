<script lang="ts">
  import type { Item } from '../../lib/types';
  import { catBg } from '../../lib/catalog';
  import { age, bytes, num, pct } from '../../lib/format';
  import { selection } from '../../lib/state/selection.svelte';
  import { session } from '../../lib/state/session.svelte';
  import Icon from '../../components/Icon.svelte';
  import Tag from '../../components/Tag.svelte';
  import ZoneTag from '../../components/ZoneTag.svelte';
  import { api } from '../../lib/api';
  import { KIND, zoneOf } from '../../lib/folders';
  import { toast } from '../../lib/state/toast.svelte';

  let { items, filtered = false }: { items: Item[]; filtered?: boolean } = $props();
  const view = $derived(session.view!);
  const parent = $derived(view.crumbs.length > 1 ? view.crumbs[view.crumbs.length - 2] : null);
  const base = $derived(view.path.replace(/\\?$/, '\\'));
</script>

<div class="@container overflow-auto rounded-xl border border-line bg-panel">
  {#if parent}
    <button class="block w-full border-b border-white/5 px-3 py-2 text-left text-muted hover:bg-panel2" onclick={() => session.openDir(parent.id)}>
      ↑ Voltar para {parent.name}
    </button>
  {/if}
  {#each items as it (it.id)}
    {@const j = session.junkById.get(it.id)}
    {@const path = base + it.name}
    {@const enter = it.is_dir && !it.link}
    {@const z = zoneOf(path)}
    {@const color = it.is_dir && z ? KIND[z.kind].bg : catBg(it.category)}
    <div id="row-{it.id}" class="grid grid-cols-[20px_12px_minmax(0,1fr)_64px_40px] @[34rem]:grid-cols-[20px_12px_minmax(0,1fr)_90px_84px_70px_44px] items-center gap-2.5 border-b border-white/5 px-3 py-1.5 hover:bg-panel2 {selection.has(it.id) ? 'bg-accent/10' : ''}">
      <input type="checkbox" checked={selection.has(it.id)} disabled={j?.safety === 'sistema' || z?.locked} title={z?.locked ? z.advice : 'Selecionar'}
        onchange={(e) => selection.set({ id: it.id, name: it.name, path, size: it.size, safety: j?.safety }, e.currentTarget.checked)} />
      <span class="size-2.5 rounded-[3px] {color}"></span>
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <!-- Nome em cima, selos embaixo: em janela pequena os dois continuam legíveis. -->
      <span class="flex min-w-0 flex-col items-start gap-0.5" title={z ? `${path}\n${z.advice}` : path}>
        <span class="max-w-full truncate {enter ? 'cursor-pointer font-medium hover:underline' : ''}" onclick={() => enter && session.openDir(it.id)}>
          {#if it.is_dir}<Icon name="folder" class="mr-1 size-3.5 text-muted" />{/if}{it.name}
        </span>
        {#if z?.warn || j || it.cloud || it.link || it.denied}
          <span class="flex max-w-full flex-wrap gap-1 [&>span]:ml-0 [&>span]:max-w-full [&>span]:truncate">
            <ZoneTag {path} />
            {#if j}<Tag safety={j.safety} title={j.what}>{j.rule_name}</Tag>{/if}
            {#if it.cloud}<Tag tone="info" title="Arquivo do OneDrive que está só na nuvem: não ocupa espaço local.">na nuvem</Tag>{/if}
            {#if it.link}<Tag tone="info" title="Atalho do sistema (link/junction): não seguido para não contar espaço duas vezes.">link</Tag>{/if}
            {#if it.denied}<Tag tone="sistema" title="Sem permissão de leitura.">sem acesso</Tag>{/if}
          </span>
        {/if}
      </span>
      <span class="hidden h-[5px] @[34rem]:block overflow-hidden rounded-full bg-panel2" title="{pct(it.size, view.size).toFixed(1)}%">
        <span class="block h-full {color}" style="width:{pct(it.size, view.size)}%"></span>
      </span>
      <span class="text-right tabular-nums">{bytes(it.size)}</span>
      <span class="hidden text-xs text-muted @[34rem]:block">{it.is_dir ? `${num(it.files)} arq.` : age(it.modified)}</span>
      <button class="btn-link !p-0" title={it.is_dir ? 'Abrir esta pasta no Explorer' : 'Abrir a pasta onde está'}
        onclick={() => api.openFolder(it.id).catch((e) => toast.show(String(e)))}>Abrir</button>
    </div>
  {/each}
  {#if view.rest_count && !filtered}
    <div class="px-3 py-2 text-[12.5px] text-muted">+ {num(view.rest_count)} itens menores ({bytes(view.rest_size)})</div>
  {/if}
  {#if !items.length}<div class="empty">{filtered ? 'Nada com esse filtro.' : 'Pasta vazia.'}</div>{/if}
</div>
