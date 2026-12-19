<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import { bytes, pct } from '../lib/format';
  import { session } from '../lib/state/session.svelte';
  import { toast } from '../lib/state/toast.svelte';
  import type { History, Places } from '../lib/types';

  let data = $state<Places>({ drives: [], places: [] });
  let history = $state<History | null>(null);
  onMount(() => {
    api.history().then((h) => (history = h)).catch(() => {});
    api.places().then((p) => (data = p)).catch((e) => toast.show(String(e)));
  });

  async function pick() {
    const path = await api.pickFolder();
    if (path) session.startScan(path);
  }
</script>

<div class="mx-auto w-full max-w-[960px] overflow-auto px-6 py-12">
  <h1 class="mb-2 text-[28px] font-semibold">O que está ocupando espaço no seu PC?</h1>
  <p class="max-w-[720px] text-[15px] text-muted">
    Escolha um disco ou uma pasta. O DiskBlitz mostra o que ocupa mais espaço, <b class="text-fg">explica o que é cada coisa</b>
    e ajuda a liberar com segurança: nada é apagado sem você confirmar, e tudo vai para a <b class="text-fg">Lixeira</b>.
  </p>

  {#if history && history.total_freed > 0}
    <div class="callout-ok mt-5 max-w-[720px]">
      ✅ Você já liberou <b>{bytes(history.total_freed)}</b> com o DiskBlitz em {history.runs} {history.runs === 1 ? 'limpeza' : 'limpezas'}.
    </div>
  {/if}

  <h3 class="mb-2.5 mt-7 text-xs font-semibold uppercase tracking-widest text-muted">Discos</h3>
  <div class="grid grid-cols-[repeat(auto-fill,minmax(220px,1fr))] gap-3">
    {#each data.drives as d}
      {@const used = pct(d.total - d.free, d.total)}
      <button class="flex flex-col gap-2 rounded-xl border border-line bg-panel p-4 text-left hover:border-accent hover:bg-panel2"
        onclick={() => session.startScan(d.path)}>
        <div class="text-base font-semibold">💽 Disco {d.path.replace('\\', '')}</div>
        <div class="h-2 overflow-hidden rounded-full bg-panel2">
          <span class="block h-full rounded-full {used > 90 ? 'bg-danger' : 'bg-accent'}" style="width:{used}%"></span>
        </div>
        <div class="text-[12.5px] text-muted">{bytes(d.free)} livres de {bytes(d.total)}</div>
      </button>
    {/each}
  </div>

  <h3 class="mb-2.5 mt-7 text-xs font-semibold uppercase tracking-widest text-muted">Atalhos</h3>
  <div class="flex flex-wrap items-center gap-2">
    {#each data.places as p}
      <button class="btn-secondary" title={p.path} onclick={() => session.startScan(p.path)}>{p.label}</button>
    {/each}
    <button class="btn-secondary" onclick={pick}>📁 Escolher outra pasta…</button>
  </div>
</div>
