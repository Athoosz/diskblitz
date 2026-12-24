<script lang="ts">
  import type { IconName } from '../components/Icon.svelte';
  import Card from '../components/Card.svelte';
  import Icon from '../components/Icon.svelte';
  import Explore from '../features/explore/Explore.svelte';
  import Junk from '../features/junk/Junk.svelte';
  import Dupes from '../features/dupes/Dupes.svelte';
  import Forgotten from '../features/forgotten/Forgotten.svelte';
  import Types from '../features/types/Types.svelte';
  import { bytes, num } from '../lib/format';
  import { session, type Tab } from '../lib/state/session.svelte';

  const s = $derived(session.summary!);
  const junk = $derived(session.junk ?? []);
  const junkSafe = $derived(junk.filter((j) => j.safety === 'seguro').reduce((a, j) => a + j.size, 0));
  const junkAll = $derived(junk.filter((j) => j.safety !== 'sistema').reduce((a, j) => a + j.size, 0));
  const forgottenTotal = $derived(session.forgotten.reduce((a, f) => a + f.size, 0));
  const dupWasted = $derived(session.dupes ? session.dupes.reduce((a, g) => a + g.wasted, 0) : null);
  const days = $derived(session.fDays >= 365 ? `${session.fDays / 365} ano(s)` : `${session.fDays} dias`);

  const tabs: { id: Tab; icon: IconName; label: string; count: () => number | null }[] = [
    { id: 'explore', icon: 'map', label: 'Explorar', count: () => null },
    { id: 'junk', icon: 'sparkle', label: 'Lixo conhecido', count: () => (session.junk ? session.junk.length : null) },
    { id: 'dupes', icon: 'copy', label: 'Duplicatas', count: () => (session.dupes ? session.dupes.length : null) },
    { id: 'forgotten', icon: 'clock', label: 'Esquecidos', count: () => session.forgotten.length },
    { id: 'types', icon: 'chart', label: 'Por tipo', count: () => null },
  ];
</script>

<div class="flex min-h-0 flex-1 flex-col gap-3 px-4.5 pt-3.5">
  <h1 class="sr-only">Resultado da análise de {s.root}</h1>
  <div class="grid shrink-0 grid-cols-5 divide-x divide-line overflow-hidden rounded-xl border border-line bg-panel">
    <Card label="Analisado" value={bytes(s.size)}
      hint="{num(s.files)} arquivos"
      detail="{num(s.dirs)} pastas · {(s.elapsed_ms / 1000).toFixed(1)} s{s.errors ? ` · ${num(s.errors)} sem acesso` : ''}" />
    <Card label="Espaço livre no disco" value={bytes(s.drive_free)} good={session.freed > 0}
      hint="de {bytes(s.drive_total)}{session.freed ? ` · você liberou ${bytes(session.freed)}` : ''}" />
    <Card label="Lixo conhecido" value={bytes(junkSafe)} good={junkSafe > 0} onclick={() => (session.tab = 'junk')}
      hint="seguro · +{bytes(junkAll - junkSafe)} a revisar" />
    <Card label="Duplicatas" value={dupWasted == null ? 'Procurar' : bytes(dupWasted)} onclick={() => (session.tab = 'dupes')}
      hint={dupWasted == null ? 'comparar conteúdo' : 'em cópias repetidas'} />
    <Card label="Esquecidos" value={bytes(forgottenTotal)} onclick={() => (session.tab = 'forgotten')}
      hint="parado há {days}" />
  </div>

  <div class="flex shrink-0 gap-1 border-b border-line" role="tablist">
    {#each tabs as t}
      {@const c = t.count()}
      <button role="tab" aria-selected={session.tab === t.id}
        class="rounded-t-lg px-3.5 py-2.5 {session.tab === t.id ? 'bg-panel text-fg shadow-[inset_0_-2px_var(--color-accent)]' : 'text-muted hover:text-fg'}"
        onclick={() => (session.tab = t.id)}>
        <Icon name={t.icon} class="mr-1 size-4" />{t.label}
        {#if c != null}<span class="ml-1 rounded-full bg-panel2 px-2 py-px text-[11.5px] text-fg">{num(c)}</span>{/if}
      </button>
    {/each}
  </div>

  <!-- Cada aba é uma coluna com altura fixa; `shrink-0` nos filhos evita que as caixas virem linhas. -->
  <div class="flex min-h-0 flex-1 flex-col overflow-auto pb-20 [&>*]:shrink-0">
    {#if session.tab === 'explore'}<Explore />
    {:else if session.tab === 'junk'}<Junk />
    {:else if session.tab === 'dupes'}<Dupes />
    {:else if session.tab === 'forgotten'}<Forgotten />
    {:else}<Types />{/if}
  </div>
</div>
