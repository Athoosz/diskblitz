<script lang="ts">
  import { toast } from '../lib/state/toast.svelte';
</script>

{#if toast.message}
  <div role="status" class="fixed left-1/2 top-16 z-[60] -translate-x-1/2 rounded-xl border border-accent/40 bg-[#1f3b31] px-4.5 py-2.5 shadow-2xl">
    {toast.message}
  </div>
{/if}
