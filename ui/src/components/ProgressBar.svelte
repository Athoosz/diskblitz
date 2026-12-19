<script lang="ts">
  /** `value` de 0 a 100; `null` = andamento sem porcentagem conhecida (barra que desliza). */
  let { value = null, label = 'Progresso' }: { value?: number | null; label?: string } = $props();
</script>

<div
  class="relative mx-auto h-2.5 w-[min(420px,80vw)] overflow-hidden rounded-full bg-panel2"
  role="progressbar"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={100}
  aria-valuenow={value == null ? undefined : Math.round(value)}
>
  {#if value == null}
    <span class="indeterminate absolute inset-y-0 w-1/3 rounded-full bg-accent"></span>
  {:else}
    <span class="block h-full rounded-full bg-accent transition-[width] duration-300" style="width:{value}%"></span>
  {/if}
</div>
