<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { bytes, num } from '../lib/format';
  import { describe } from '../lib/describe';
  import { selection } from '../lib/state/selection.svelte';
  import { session } from '../lib/state/session.svelte';
  import { trash } from '../lib/state/trash.svelte';
  import Tag from './Tag.svelte';
  import Who from './Who.svelte';
  import ZoneTag from './ZoneTag.svelte';

  const items = $derived(selection.list);
  const review = $derived(items.filter((i) => i.safety !== 'seguro'));
  // Itens cuja exclusão é uma escolha do usuário (ex.: shaders de jogos) exigem um "entendi" explícito.
  const cautions = $derived([...new Set(items.map((i) => session.junkById.get(i.id)?.caution).filter(Boolean))] as string[]);
  let ack = $state(false);
  $effect(() => { if (trash.phase === 'confirm') ack = false; });
  const canGo = $derived(!trash.busy && (cautions.length === 0 || ack));
</script>

<Dialog.Root bind:open={() => trash.open, (v) => (trash.open = v)}>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-50 bg-black/65" />
    <Dialog.Content class="fixed left-1/2 top-1/2 z-50 flex max-h-[86vh] w-[min(720px,92vw)] -translate-x-1/2 -translate-y-1/2 flex-col rounded-2xl border border-line bg-panel p-5">
      {#if trash.phase === 'confirm'}
        <Dialog.Title class="mb-1.5 text-[19px] font-semibold">Mover para a Lixeira?</Dialog.Title>
        <Dialog.Description class="note">Confira a lista. Para tirar algum item, feche esta janela e desmarque-o.</Dialog.Description>
        <div class="my-3 overflow-auto rounded-[10px] border border-line">
          {#each items.slice(0, 200) as i (i.id)}
            {@const d = describe(i.path, { junk: session.junkById.get(i.id) })}
            <div class="grid grid-cols-[minmax(0,1fr)_100px] items-center gap-2.5 px-3.5 py-2 text-[13px]">
              <Who d={{ ...d, title: i.title ?? d.title }} path={i.path}>
                {#snippet tags()}
                  <ZoneTag path={i.path} />
                  {#if i.safety && i.safety !== 'seguro'}<Tag safety={i.safety} />
                  {:else if !i.safety}<Tag tone="revisar">não classificado</Tag>{/if}
                  {#if session.junkById.get(i.id)?.caution}<Tag tone="revisar">decisão sua</Tag>{/if}
                {/snippet}
              </Who>
              <span class="text-right tabular-nums">{bytes(i.size)}</span>
            </div>
          {/each}
        </div>
        {#if items.length > 200}<div class="note">… e mais {num(items.length - 200)} itens.</div>{/if}
        <div class="callout-ok">
          Nada é apagado de forma permanente: tudo vai para a <b>Lixeira do Windows</b> e pode ser restaurado até você esvaziá-la.
          O que estiver em uso, ou não couber na Lixeira, é pulado e listado para você. Pastas comuns vão inteiras ou ficam como estão.
        </div>
        {#if review.length}
          <div class="callout-warn">
            {num(review.length)} {review.length === 1 ? 'item não está' : 'itens não estão'} marcados como “Seguro”. Confira se não precisa deles.
          </div>
        {/if}
        {#each cautions as c}<div class="callout-warn"><b>A decisão é sua.</b> {c}</div>{/each}
        {#if cautions.length}
          <label class="mt-3 flex cursor-pointer items-start gap-2.5 rounded-[10px] border border-warn/40 px-3 py-2.5 text-[13px]">
            <input type="checkbox" bind:checked={ack} />
            <span>Entendi o aviso acima e quero mover para a Lixeira mesmo assim.</span>
          </label>
        {/if}
        {#if trash.busy}
          <div class="mt-3.5 rounded-[10px] border border-line px-3.5 py-2.5 text-[13px]" role="status" aria-live="polite">
            <div class="mb-1.5 flex items-center justify-between gap-3">
              <span>Movendo para a Lixeira…{trash.progress ? ` ${num(trash.progress.done)} itens verificados` : ''}</span>
            </div>
            <div class="h-1.5 overflow-hidden rounded-full bg-panel2"><span class="block h-full w-1/3 animate-pulse rounded-full bg-accent"></span></div>
            {#if trash.progress}<div class="mt-1.5 truncate text-xs text-muted">{trash.progress.current}</div>{/if}
          </div>
        {/if}
        <div class="mt-3.5 flex justify-end gap-2">
          <button class="btn-secondary" disabled={trash.busy} onclick={() => trash.close()}>Cancelar</button>
          <button class="btn-primary" disabled={!canGo} onclick={() => trash.run()}>
            {trash.busy ? 'Movendo para a Lixeira…' : `Mover ${num(items.length)} ${items.length === 1 ? 'item' : 'itens'} (${bytes(selection.size)})`}
          </button>
        </div>
      {:else if trash.phase === 'failures' && trash.result}
        {@const r = trash.result}
        <Dialog.Title class="mb-1.5 text-[19px] font-semibold">{r.moved.length ? 'Pronto, com algumas exceções' : 'Nada foi movido'}</Dialog.Title>
        <Dialog.Description class="note">
          {bytes(r.freed)} liberados · {num(r.skipped)} {r.skipped === 1 ? 'item pulado' : 'itens pulados'}
        </Dialog.Description>
        <div class="my-3 overflow-auto rounded-[10px] border border-line">
          {#each r.failed as f}
            <div class="px-3.5 py-2 text-[13px]">
              <div class="truncate text-left" style="direction: rtl" title={f.path}><bdi>{f.path}</bdi></div>
              <div class="text-xs text-muted">{f.reason}</div>
            </div>
          {/each}
          {#if r.skipped > r.failed.length}
            <div class="px-3.5 py-2 text-xs text-muted">… e mais {num(r.skipped - r.failed.length)} itens.</div>
          {/if}
        </div>
        <div class={r.moved.length ? 'callout-warn' : 'callout-err'}>
          Itens em uso por programas abertos foram pulados. Em caches e temporários o resto é movido; uma pasta comum com algo aberto fica inteira onde está.
          Para limpar também esses, feche os programas e analise de novo.
        </div>
        <div class="mt-3.5 flex justify-end">
          <button class="btn-primary" onclick={() => trash.close()}>Entendi</button>
        </div>
      {/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
