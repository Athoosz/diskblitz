<script lang="ts">
  let { label, value, hint, good = false, onclick }: {
    label: string; value: string; hint: string; good?: boolean; onclick?: () => void;
  } = $props();
  const base = 'flex flex-col gap-0.5 rounded-xl border border-line bg-panel px-3.5 py-3 text-left';
</script>

{#snippet body()}
  <span class="text-xs text-muted">{label}</span>
  <span class="text-[22px] font-semibold tabular-nums {good ? 'text-accent' : ''}">{value}</span>
  <span class="text-xs text-muted">{hint}</span>
{/snippet}

{#if onclick}
  <button class="{base} hover:border-accent" {onclick}>{@render body()}</button>
{:else}
  <div class={base}>{@render body()}</div>
{/if}
