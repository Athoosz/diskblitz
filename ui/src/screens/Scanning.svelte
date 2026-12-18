<script lang="ts">
  import { api } from '../lib/api';
  import Spinner from '../components/Spinner.svelte';
  import { bytes, duration, num } from '../lib/format';
  import { session } from '../lib/state/session.svelte';

  // O tempo decorrido anda sozinho, mesmo entre um evento de progresso e outro.
  let now = $state(performance.now());
  $effect(() => {
    const t = setInterval(() => (now = performance.now()), 500);
    return () => clearInterval(t);
  });

  const p = $derived(session.progress);
  const elapsed = $derived(now - session.scanStartedAt);
  // Só há porcentagem ao analisar um disco inteiro (sabemos quanto espaço ele usa).
  const percent = $derived(p && p.estimated > 0 ? Math.min(99, (p.bytes / p.estimated) * 100) : null);
  const meta = $derived.by(() => {
    const parts = [`⏱ ${duration(elapsed)}`];
    if (percent != null) {
      parts.push(`≈ ${Math.floor(percent)}% do espaço usado do disco`);
      // Estimativa grosseira (a velocidade varia por pasta): só depois de dados suficientes.
      if (percent >= 8 && elapsed > 5000) parts.push(`faltam ~${duration((elapsed * (100 - percent)) / percent)}`);
    }
    if (p?.denied) parts.push(`🔒 ${num(p.denied)} sem acesso`);
    return parts.join(' · ');
  });
</script>

<div class="m-auto max-w-[640px] p-6 text-center">
  <Spinner />
  <h2 class="text-xl font-semibold">Analisando {session.scanPath}</h2>
  <div class="my-5 flex justify-center gap-8">
    {#each [[num(p?.files ?? 0), 'arquivos'], [num(p?.dirs ?? 0), 'pastas'], [bytes(p?.bytes ?? 0), 'encontrados']] as [v, l]}
      <div class="flex flex-col"><b class="text-[26px] tabular-nums">{v}</b><span class="text-[12.5px] text-muted">{l}</span></div>
    {/each}
  </div>
  {#if percent != null}
    <div class="mx-auto mb-2.5 h-2.5 w-[min(420px,80vw)] overflow-hidden rounded-full bg-panel2">
      <span class="block h-full rounded-full bg-accent transition-[width] duration-300" style="width:{percent}%"></span>
    </div>
  {/if}
  <div class="note mb-2 min-h-5">{meta}</div>
  <div class="mb-5 h-[18px] truncate text-xs text-muted" style="direction: rtl">{p?.current ?? ''}</div>
  <button class="btn-secondary" onclick={() => api.cancel()}>Cancelar</button>
</div>
