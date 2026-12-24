<script lang="ts" module>
  // Desenhos em 24×24, mesmo traço em todos.
  const PATHS = {
    map: 'M3 3h8v18H3zM15 3h6v10h-6zM15 17h6v4h-6z',
    sparkle: 'M12 3l2 6 6 2-6 2-2 6-2-6-6-2 6-2zM19 17v4M17 19h4',
    copy: 'M9 9h11v11H9zM5 15H4V4h11v1',
    clock: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2',
    chart: 'M5 21V11M12 21V4M19 21v-7',
    drive: 'M3 13h18v7H3zM3 13l3-9h12l3 9M7 16.5h.01M11 16.5h.01',
    folder: 'M3 6h6l2 2h10v11H3z',
    check: 'M20 6L9 17l-5-5',
    alert: 'M12 4l9 16H3zM12 10v4M12 17h.01',
    lock: 'M6 11h12v10H6zM8 11V8a4 4 0 0 1 8 0v3',
  } as const;
  export type IconName = keyof typeof PATHS;
</script>

<script lang="ts">
  let { name, class: cls = 'size-4' }: { name: IconName; class?: string } = $props();
</script>

<svg class="inline-block shrink-0 align-[-0.15em] {cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor"
  stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={PATHS[name]} /></svg>
