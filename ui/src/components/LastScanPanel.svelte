<script lang="ts">
  import { age, bytes } from '../lib/format';
  import type { LastScan } from '../lib/lastScan';
  import { session } from '../lib/state/session.svelte';
  import Tag from './Tag.svelte';

  let { scan }: { scan: LastScan } = $props();
  const rows = $derived([
    ['Lixo seguro para limpar', scan.safe],
    ['Para revisar', scan.review],
    ['Esquecidos', scan.forgotten],
  ] as const);
</script>

<section class="rounded-xl border border-line bg-panel p-4" aria-labelledby="last-scan">
  <h2 id="last-scan" class="text-base font-semibold">Na última análise</h2>
  <p class="truncate text-[12.5px] text-muted" title={scan.root}>{scan.root} · {age(Math.floor(scan.when / 1000))}</p>

  <dl class="mt-3 divide-y divide-line">
    {#each rows as [label, size]}
      <div class="flex justify-between gap-3 py-1.5"><dt>{label}</dt><dd class="font-semibold tabular-nums">{bytes(size)}</dd></div>
    {/each}
  </dl>

  {#if scan.top.length}
    <h3 class="mb-1 mt-4 text-[12.5px] text-muted">O que mais ocupava</h3>
    <ul class="flex flex-col gap-1.5 text-[13px]">
      {#each scan.top as t}
        <li class="flex items-center gap-2">
          <span class="truncate" title={t.name}>{t.name}</span>
          <Tag safety={t.safety} />
          <span class="ml-auto whitespace-nowrap tabular-nums">{bytes(t.size)}</span>
        </li>
      {/each}
    </ul>
  {/if}

  <button class="btn-primary mt-4 w-full" onclick={() => session.startScan(scan.root)}>Analisar de novo</button>
  <p class="note mt-2">Os valores são daquele momento. Analise de novo antes de limpar.</p>
</section>
