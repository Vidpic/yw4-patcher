<script lang="ts">
  import type { Progress } from './api';

  // null while the patch itself is being read
  let { progress }: { progress: Progress | null } = $props();

  const percent = $derived(progress ? Math.floor((progress.done / progress.total) * 100) : null);
  const finishing = $derived(percent === 100);
  const title = $derived(
    percent === null ? 'Patch wird gelesen …'
    : finishing ? 'Datei wird abgeschlossen …'
    : 'Neues Update wird geschrieben …',
  );

  const gb = (n: number) => (n / 1e9).toLocaleString('de-DE', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

  const left = $derived.by(() => {
    if (!progress?.speed) return '';
    const s = (progress.total - progress.done) / progress.speed;
    if (s >= 90) return `noch etwa ${Math.round(s / 60)} Minuten`;
    return s >= 10 ? `noch etwa ${Math.round(s / 10) * 10} Sekunden` : 'gleich fertig';
  });
</script>

<div class="bg-neutral text-neutral-content my-auto rounded-3xl px-8 pt-6 pb-7">
  <!-- as tall as the percentage, so that nothing moves when it appears -->
  <div class="flex h-10 items-end justify-between gap-4">
    <h2 class="text-xl" aria-live="polite">{title}</h2>
    {#if percent !== null}<span class="text-4xl leading-none font-black tabular-nums">{percent} %</span>{/if}
  </div>
  <div class="gauge mt-14 mb-5" role="progressbar" aria-label="Fortschritt" aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent ?? undefined}>
    {#if percent === null}
      <div class="waiting"><span class="flame"></span></div>
    {:else}
      <div style:width="{percent}%" style:--full="{10000 / Math.max(percent, 1)}%"><span class="flame"></span></div>
    {/if}
  </div>
  <div class="flex h-5 justify-between text-sm tabular-nums">
    {#if progress}
      <span>{gb(progress.done)} von {gb(progress.total)} GB</span>
      <span>{finishing ? '' : left}</span>
    {/if}
  </div>
</div>
