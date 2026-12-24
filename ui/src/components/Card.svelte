<script lang="ts">
  let { label, value, hint, detail = '', good = false, onclick }: {
    label: string; value: string; hint: string; detail?: string; good?: boolean; onclick?: () => void;
  } = $props();
  const base = 'flex min-w-0 flex-col px-3.5 py-2 text-left';
</script>

{#snippet body()}
  <span class="truncate text-xs text-muted">{label}</span>
  <span class="truncate text-lg font-semibold tabular-nums {good ? 'text-accent' : ''}">{value}</span>
  <span class="truncate text-xs text-muted">{hint}</span>
{/snippet}

{#if onclick}
  <button class="{base} bg-transparent hover:bg-panel2" title={hint} {onclick}>{@render body()}</button>
{:else}
  <div class={base} title={detail ? `${hint} · ${detail}` : hint}>{@render body()}</div>
{/if}
