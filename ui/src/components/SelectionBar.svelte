<script lang="ts">
  import { bytes, num } from '../lib/format';
  import { selection } from '../lib/state/selection.svelte';
  import { trash } from '../lib/state/trash.svelte';
</script>

{#if selection.count > 0}
  <div class="fixed bottom-4 left-1/2 z-20 flex -translate-x-1/2 items-center gap-2.5 rounded-2xl border border-line bg-[#222937] py-2 pl-4.5 pr-2 shadow-2xl">
    <div class="mr-2">
      <b>{num(selection.count)} {selection.count === 1 ? 'item' : 'itens'}</b> · <b>{bytes(selection.size)}</b>
    </div>
    <button class="btn-ghost" onclick={() => selection.clear()}>Limpar seleção</button>
    <button class="btn-primary" onclick={() => trash.review()}>Revisar e mover para a Lixeira</button>
  </div>
{/if}
