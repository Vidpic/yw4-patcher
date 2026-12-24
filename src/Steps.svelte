<script lang="ts">
  import Badge from './Badge.svelte';
  import type { Step } from './steps';

  let { steps, onpick }: { steps: Step[]; onpick: (step: number) => void } = $props();
</script>

<ol class="steps-line">
  {#each steps as { name, state, open, reached }, i (name)}
    <li class={{ reached }} aria-current={state === 'current' ? 'step' : undefined}>
      <button disabled={!open} onclick={() => onpick(i + 1)} aria-label="Schritt {i + 1}: {name}">
        <Badge step={i + 1} {state} />
        <span class={['text-xs', state === 'waiting' && 'text-[#6f6596]']}>{name}</span>
      </button>
    </li>
  {/each}
</ol>
