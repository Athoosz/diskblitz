<script lang="ts">
  import SelectionBar from './components/SelectionBar.svelte';
  import Toast from './components/Toast.svelte';
  import TrashDialog from './components/TrashDialog.svelte';
  import Home from './screens/Home.svelte';
  import Results from './screens/Results.svelte';
  import Scanning from './screens/Scanning.svelte';
  import { session } from './lib/state/session.svelte';
</script>

<div class="flex h-full flex-col">
  <header class="flex items-center gap-4 border-b border-line bg-panel px-4.5 py-2.5">
    <div class="flex items-center gap-2.5 text-base font-bold tracking-wide">
      <img src="/logo.png" alt="" class="size-6" />
      DiskBlitz
    </div>
    <div class="flex-1 truncate text-muted">{session.screen === 'results' ? session.summary?.root : ''}</div>
    {#if session.screen === 'results'}
      <button class="btn-ghost" onclick={() => session.goHome()}>← Nova análise</button>
    {/if}
  </header>

  <main class="flex min-h-0 flex-1">
    {#if session.screen === 'home'}<div class="flex min-h-0 flex-1 overflow-auto"><Home /></div>
    {:else if session.screen === 'scan'}<div class="flex min-h-0 flex-1"><Scanning /></div>
    {:else}<Results />{/if}
  </main>

  {#if session.screen === 'results'}<SelectionBar />{/if}
  <TrashDialog />
  <Toast />
</div>
