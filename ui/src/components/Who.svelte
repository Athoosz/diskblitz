<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Described } from '../lib/describe';

  /** Título legível + o que é/onde mora + caminho técnico (detalhe). */
  let { d, path, tags }: { d: Described; path: string; tags?: Snippet } = $props();
</script>

<span class="flex min-w-0 flex-col gap-px" title={path}>
  <span class="truncate font-medium">{d.title}{#if tags}{@render tags()}{/if}</span>
  <span class="truncate text-[12.5px] text-muted">{d.sub}</span>
  <span class="truncate text-left text-[11px] text-[#5f6980]" style="direction: rtl"><bdi>{path}</bdi></span>
</span>
