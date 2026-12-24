<script lang="ts">
  import type { State } from './steps';

  let { step, state }: { step: number; state: State } = $props();
</script>

<span class={['badge-step', state]}>
  {#if state === 'done'}
    <svg viewBox="0 0 20 20" role="img" aria-label="Schritt {step} erledigt" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
      <path d="M4 10.5l4 4L16 6" />
    </svg>
  {:else}{step}{/if}
</span>
