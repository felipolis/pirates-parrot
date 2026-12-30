<!--
  A looping re-enactment of a dictation: the words appear in the parrot's
  speech bubble as they are "spoken", then the text lands in the terminal.
-->
<script lang="ts">
  import type { Mood } from '@pirates-parrot/ui/mood';
  import Parrot from '@pirates-parrot/ui/Parrot.svelte';
  import type { ParrotSkin } from '@pirates-parrot/ui/skins';
  import { MediaQuery } from 'svelte/reactivity';

  interface Props {
    /** The parrot sitting next to the terminal. */
    skin: ParrotSkin;
  }

  let { skin }: Props = $props();

  const PHRASES = [
    'Refactor the login handler so it returns a 401 instead of throwing.',
    'Write tests for the date parser, and cover leap years.',
    'Explain why this query is slow and suggest an index.',
  ].map((phrase) => phrase.split(' '));

  /** Roughly the pace of someone dictating. */
  const WORD_DELAY_MS = 280;
  const FIRST_WORD_DELAY_MS = 1100;
  const PASTE_DELAY_MS = 750;
  const PASTED_HOLD_MS = 2800;

  /** How far the beak opens on alternate words, as a microphone level. */
  const SPEAKING_LEVELS = [0.9, 0.35];

  interface Step {
    phrase: number;
    /** How many words of the phrase have been heard. */
    heard: number;
    pasted: boolean;
  }

  const FIRST_STEP: Step = { phrase: 0, heard: 0, pasted: false };

  function wordsOf(phrase: number): string[] {
    return PHRASES[phrase] ?? [];
  }

  /** Without motion, a finished dictation stands in for the loop. */
  const FINISHED_STEP: Step = { phrase: 0, heard: wordsOf(0).length, pasted: true };

  function nextStep(step: Step): Step {
    if (step.pasted) return { phrase: (step.phrase + 1) % PHRASES.length, heard: 0, pasted: false };
    if (step.heard < wordsOf(step.phrase).length) return { ...step, heard: step.heard + 1 };
    return { ...step, pasted: true };
  }

  function delayBefore(next: Step, current: Step): number {
    if (current.pasted) return PASTED_HOLD_MS;
    if (next.pasted) return PASTE_DELAY_MS;
    return current.heard === 0 ? FIRST_WORD_DELAY_MS : WORD_DELAY_MS;
  }

  /** The parrot listens while words come in, thinks before pasting, then cheers. */
  function moodOf(step: Step): Mood {
    if (step.pasted) return 'happy';
    return step.heard === wordsOf(step.phrase).length ? 'thinking' : 'listening';
  }

  const reducedMotion = new MediaQuery('(prefers-reduced-motion: reduce)', false);
  let step = $state(FIRST_STEP);

  $effect(() => {
    if (reducedMotion.current) return;
    const current = step;
    const next = nextStep(current);
    const timer = setTimeout(() => (step = next), delayBefore(next, current));
    return () => clearTimeout(timer);
  });

  const shown = $derived(reducedMotion.current ? FINISHED_STEP : step);
  const heardWords = $derived(wordsOf(shown.phrase).slice(0, shown.heard));
  const heardText = $derived(heardWords.join(' '));
  /** The newest word is dimmed until the next one confirms it, as in the app. */
  const isTentative = $derived(shown.heard < wordsOf(shown.phrase).length);
  const level = $derived(shown.heard === 0 ? 0 : (SPEAKING_LEVELS[shown.heard % 2] ?? 0));
</script>

<figure class="desktop" aria-hidden="true">
  <div class="terminal">
    <div class="title-bar">
      <span class="lights"></span>
      <span class="title">~/projects/api</span>
    </div>
    <div class="screen">
      <p class="dim">Ready when you are. What should we work on?</p>
      <p class="prompt">
        <span class="caret">›</span>{#if shown.pasted}<span class="pasted">
            {heardText}
          </span>{/if}<span class="cursor"></span>
      </p>
    </div>
  </div>

  <div class="widget">
    <div class="bubble">
      <p class="status" class:done={shown.pasted}>
        <span class="dot"></span>
        {shown.pasted ? 'Pasted!' : 'Listening'}
      </p>
      <p class="words" class:placeholder={!heardText}>
        {#if isTentative && heardText}
          {heardWords.slice(0, -1).join(' ')} <span class="tentative">{heardWords.at(-1)}</span>
        {:else}
          {heardText || 'Speak up, I’m all ears…'}
        {/if}
      </p>
    </div>
    <Parrot {skin} mood={moodOf(shown)} {level} size={92} />
  </div>
</figure>

<style>
  /* A terminal on the desktop, with the parrot widget in its corner. */
  .desktop {
    position: relative;
    margin: 0;
    padding-bottom: 72px;
  }

  .terminal {
    overflow: hidden;
    border: 1px solid var(--terminal-line);
    border-radius: 12px;
    background: var(--terminal);
    box-shadow: 0 30px 60px rgb(0 0 0 / 45%);
  }

  .title-bar {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 11px 14px;
    border-bottom: 1px solid var(--terminal-line);
  }

  /* The three window buttons, drawn as one element. */
  .lights {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--terminal-button);
    box-shadow:
      16px 0 var(--terminal-button),
      32px 0 var(--terminal-button);
  }

  .title {
    margin-left: 32px;
    color: var(--foam-faint);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .screen {
    display: grid;
    gap: 14px;
    min-height: 210px;
    padding: 20px 20px 96px;
    font-family: var(--font-mono);
    font-size: 14px;
    line-height: 1.6;
  }

  .dim {
    color: var(--foam-faint);
  }

  /* Text flows inline so the cursor follows the last word when it wraps. */
  .prompt {
    padding-left: 1.4em;
    color: var(--foam);
    text-indent: -1.4em;
  }

  .caret {
    display: inline-block;
    width: 1.4em;
    color: var(--brass-light);
    text-indent: 0;
  }

  .pasted {
    animation: land 260ms ease-out;
  }

  .cursor {
    display: inline-block;
    width: 8px;
    height: 1.1em;
    margin-left: 2px;
    vertical-align: text-bottom;
    background: var(--foam-soft);
    animation: blink 1.1s steps(1) infinite;
  }

  /* The widget sits over the terminal's bottom-right corner, as on a real desktop. */
  .widget {
    position: absolute;
    right: -12px;
    bottom: 0;
    display: flex;
    align-items: flex-end;
    gap: 4px;
  }

  .bubble {
    position: relative;
    width: min(300px, 62vw);
    margin-bottom: 64px;
    padding: 10px 14px 12px;
    border: 1.5px solid var(--ink);
    border-radius: 16px;
    background: var(--parchment);
    box-shadow: 0 10px 24px rgb(0 0 0 / 40%);
    color: var(--ink);
  }

  /* Tail pointing at the parrot. */
  .bubble::after {
    content: '';
    position: absolute;
    right: -8px;
    bottom: 14px;
    width: 14px;
    height: 14px;
    border-top: 1.5px solid var(--ink);
    border-right: 1.5px solid var(--ink);
    background: var(--parchment);
    transform: rotate(45deg);
  }

  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-bottom: 5px;
    border-bottom: 1px solid rgb(51 36 26 / 25%);
    color: var(--ink-soft);
    font-family: var(--font-print-caps);
    font-size: 15px;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--scarlet);
    animation: pulse 1.2s ease-in-out infinite;
  }

  .done {
    color: var(--kelp);
  }

  .done .dot {
    background: var(--kelp);
    animation: none;
  }

  .words {
    min-height: 3.2em;
    padding-top: 6px;
    font-size: 15px;
    font-weight: 650;
    line-height: 1.45;
  }

  .tentative {
    color: var(--ink-faint);
  }

  .placeholder {
    color: var(--ink-soft);
    font-family: var(--font-print);
    font-size: 16px;
    font-style: italic;
    font-weight: 400;
  }

  .widget > :global(svg) {
    flex: none;
  }

  @keyframes blink {
    50% {
      opacity: 0;
    }
  }

  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }

  @keyframes land {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .cursor,
    .dot,
    .pasted {
      animation: none;
    }
  }
</style>
