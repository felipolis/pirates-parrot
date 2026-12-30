<!--
  First-run guide, shown instead of the settings while the speech model is
  missing: get the model, then try a first dictation. It can be skipped at any
  point; the settings hold everything it does.
-->
<script lang="ts">
  import Button from '@pirates-parrot/ui/Button.svelte';
  import Keycaps from '@pirates-parrot/ui/Keycaps.svelte';
  import { onMount } from 'svelte';
  import { onEvent } from '../lib/api/events';
  import type { EngineStatus } from '../lib/api/types';
  import { shortcutKeys } from '../lib/shortcut';
  import Card from '../lib/ui/Card.svelte';
  import ModelSection from './ModelSection.svelte';

  interface Props {
    engine: EngineStatus;
    shortcut: string;
    onError: (error: unknown) => void;
    /** Leaves the guide for the settings. */
    onDone: () => void;
  }

  let { engine, shortcut, onError, onDone }: Props = $props();

  /** What the first dictation produced, once there was one. */
  let firstWords = $state<string | null>(null);

  const ready = $derived(engine.state === 'ready');

  onMount(() => {
    const subscription = onEvent('dictation-result', (result) => {
      if (result.kind === 'delivered') firstWords = result.text;
    }).catch((error: unknown) => {
      onError(error);
      return null;
    });
    return () => void subscription.then((unlisten) => unlisten?.());
  });
</script>

<header>
  <p class="step">Step {ready ? 2 : 1} of 2</p>
  {#if firstWords !== null}
    <h2>It heard you!</h2>
    <p class="lead">
      That’s all there is to it. Pick a parrot, a language and more in the settings.
    </p>
  {:else if ready}
    <h2>Now say hello</h2>
    <p class="lead">Your parrot is awake and waiting for its first words.</p>
  {:else}
    <h2>Welcome aboard!</h2>
    <p class="lead">Talk, and your parrot writes it down in whatever app you’re using.</p>
  {/if}
</header>

{#if !ready}
  <ModelSection {engine} {shortcut} />
{:else if firstWords === null}
  <Card>
    <ol>
      <li>Click into any text box, in any app.</li>
      <li>Press <Keycaps keys={shortcutKeys(shortcut)} /> and say something.</li>
      <li>Press it again. Your words land right where you clicked.</li>
    </ol>
  </Card>
{:else}
  <blockquote>{firstWords}</blockquote>
{/if}

<footer>
  {#if firstWords !== null}
    <Button variant="primary" onclick={onDone}>Set sail</Button>
  {:else}
    <Button variant="quiet" onclick={onDone}>Skip to the settings</Button>
  {/if}
</footer>

<style>
  /* Lines the quiet button's text up with everything above it. */
  footer :global(.quiet) {
    margin-left: -12px;
  }

  .step {
    margin-bottom: 8px;
    color: var(--lagoon-deep);
    font-weight: 800;
  }

  h2 {
    font-size: 38px;
  }

  .lead {
    margin-top: 6px;
    color: var(--ink-soft);
    font-size: 17px;
  }

  ol {
    display: grid;
    gap: 16px;
    margin: 0;
    padding: 0;
    counter-reset: step;
    list-style: none;
  }

  li {
    counter-increment: step;
    padding: 5px 0 5px 50px;
    position: relative;
    font-size: 16px;
    font-weight: 600;
  }

  li::before {
    content: counter(step);
    position: absolute;
    top: 0;
    left: 0;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 12px;
    background: var(--sun);
    color: var(--on-vivid);
    font-family: var(--font-display);
    font-size: 18px;
  }

  blockquote {
    margin: 0;
    padding: 22px 24px;
    border-radius: 24px 24px 24px 6px;
    background: var(--lagoon-wash);
    font-size: 19px;
    font-weight: 700;
    overflow-wrap: anywhere;
  }
</style>
