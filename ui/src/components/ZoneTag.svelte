<script lang="ts">
  import { zoneOf } from '../lib/folders';
  import Tag from './Tag.svelte';

  let { path }: { path: string } = $props();
  const z = $derived(zoneOf(path));
</script>

{#if z?.warn}<Tag tone={z.locked ? 'sistema' : 'revisar'} title={z.advice}>{#if z.locked}<b class="text-danger">{z.warn}</b>{:else}{z.warn}{/if}</Tag>{/if}
