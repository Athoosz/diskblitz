<script lang="ts" generics="T">
  import type { Snippet } from 'svelte';
  import { num } from '../lib/format';

  /** Lista com "Ver todos": mostra só os primeiros itens até a pessoa pedir mais. */
  let { items, initial = 5, row }: { items: T[]; initial?: number; row: Snippet<[T]> } = $props();
  let all = $state(false);
  const shown = $derived(all ? items : items.slice(0, initial));
</script>

<div class="border-t border-line">
  {#each shown as it}{@render row(it)}{/each}
</div>
{#if !all && items.length > initial}
  <div class="px-3.5 pb-2.5 pt-1.5">
    <button class="btn-link" onclick={() => (all = true)}>Ver todos ({num(items.length)})</button>
  </div>
{/if}
