<script lang="ts">
  import type { Snippet } from 'svelte';
  import { SAFETY } from '../lib/catalog';
  import type { Safety } from '../lib/types';

  /** Selo de segurança (Seguro / Revisar / Sistema) ou um selo livre com `tone`. */
  let { safety, tone, title, children }: {
    safety?: Safety; tone?: 'info' | Safety; title?: string; children?: Snippet;
  } = $props();

  const TONES: Record<Safety | 'info', string> = {
    seguro: SAFETY.seguro.cls, revisar: SAFETY.revisar.cls, sistema: SAFETY.sistema.cls,
    info: 'bg-blue-400/15 text-blue-200',
  };
  const key = $derived(safety ?? tone ?? 'info');
</script>

<span class="ml-1.5 whitespace-nowrap rounded-full px-1.5 py-px align-[1px] text-[11px] {TONES[key]}"
  title={title ?? (safety ? SAFETY[safety].hint : undefined)}>
  {#if children}{@render children()}{:else if safety}{SAFETY[safety].label}{/if}
</span>
