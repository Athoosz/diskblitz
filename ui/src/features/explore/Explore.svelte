<script lang="ts">
  import { bytes, num } from '../../lib/format';
  import { session } from '../../lib/state/session.svelte';
  import Icon from '../../components/Icon.svelte';
  import FileList from './FileList.svelte';
  import Treemap from './Treemap.svelte';

  const view = $derived(session.view!);

  // Backspace volta uma pasta.
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Backspace' && session.tab === 'explore' && view.crumbs.length > 1) {
      session.openDir(view.crumbs[view.crumbs.length - 2].id);
    }
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="flex min-h-0 flex-1 flex-col !shrink">
  <div class="flex flex-wrap items-center gap-0.5 py-2 text-[13px]">
    {#each view.crumbs as c, i (c.id)}
      {#if i}<span class="text-line">›</span>{/if}
      <button class="rounded-lg px-2 py-0.5 hover:bg-panel2 hover:text-fg {i === view.crumbs.length - 1 ? 'font-semibold text-fg' : 'text-muted'}"
        onclick={() => session.openDir(c.id)}>{#if i === 0}<Icon name="drive" class="mr-1 size-3.5" />{/if}{c.name}</button>
    {/each}
    <span class="note ml-2.5">{bytes(view.size)} · {num(view.files)} arquivos</span>
  </div>
  <div class="grid min-h-0 flex-1 grid-cols-[1.25fr_1fr] gap-3 pb-16">
    <Treemap />
    <FileList />
  </div>
</div>
