<!--
  The parrot's speech bubble: live transcript while listening, then a short
  confirmation of what happened to the text.
-->
<script lang="ts" module>
  export interface Feedback {
    tone: 'success' | 'neutral' | 'error';
    message: string;
  }
</script>

<script lang="ts">
  import { faCheck, faXmark } from '@fortawesome/free-solid-svg-icons';
  import Icon from '@pirates-parrot/ui/Icon.svelte';
  import type { Corner, DictationPhase, LiveTranscript } from '../lib/api/types';

  interface Props {
    /** Corner of the widget holding the parrot; the bubble's tail points there. */
    corner: Corner;
    phase: DictationPhase;
    transcript: LiveTranscript;
    feedback: Feedback | null;
    elapsedMs: number;
    onFinish: () => void;
    onDiscard: () => void;
  }

  let { corner, phase, transcript, feedback, elapsedMs, onFinish, onDiscard }: Props = $props();

  let textElement = $state<HTMLParagraphElement>();

  const isSilent = $derived(!transcript.confirmed && !transcript.tentative);

  const status = $derived(
    feedback?.message ?? (phase === 'finishing' ? 'Writing it down…' : 'Listening'),
  );
  const tone = $derived(feedback?.tone ?? (phase === 'listening' ? 'live' : 'neutral'));

  // Keep the newest words in view as the transcript grows.
  $effect(() => {
    void transcript;
    textElement?.scrollTo({ top: textElement.scrollHeight });
  });

  function formatElapsed(milliseconds: number): string {
    const seconds = Math.max(0, Math.floor(milliseconds / 1000));
    return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
  }
</script>

<section class="bubble {corner}">
  <header class="status {tone}">
    <span class="dot" aria-hidden="true"></span>
    <!-- Only the status is announced: the timer and the live transcript change
         too often to be read aloud. -->
    <span class="label" role="status">{status}</span>
    {#if phase === 'listening' && !feedback}
      <span class="elapsed" aria-hidden="true">{formatElapsed(elapsedMs)}</span>
      <div class="actions">
        <button class="action discard" title="Discard" aria-label="Discard" onclick={onDiscard}>
          <Icon icon={faXmark} size={15} />
        </button>
        <button class="action finish" title="Done" aria-label="Done" onclick={onFinish}>
          <Icon icon={faCheck} size={14} />
        </button>
      </div>
    {/if}
  </header>

  {#if !isSilent}
    <p class="text" bind:this={textElement}>
      {transcript.confirmed} <span class="tentative">{transcript.tentative}</span>
    </p>
  {:else if phase === 'listening'}
    <p class="text placeholder">Speak up, I’m all ears…</p>
  {/if}
</section>

<style>
  .bubble {
    --edge: 1.5px solid var(--line);

    position: absolute;
    left: 10px;
    right: 10px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 130px;
    padding: 12px 12px 14px 18px;
    border: var(--edge);
    border-radius: 24px;
    background: var(--surface);
    box-shadow: 0 5px 14px rgb(10 20 45 / 22%);
  }

  /*
    The bubble sits on the side of the parrot facing the screen center and grows
    away from it.
  */
  .bottomLeft,
  .bottomRight {
    bottom: 106px;
  }

  .topLeft,
  .topRight {
    top: 106px;
  }

  /* Tail pointing at the parrot: the outer half of a rounded diamond. */
  .bubble::after {
    content: '';
    position: absolute;
    width: 18px;
    height: 18px;
    background: var(--surface);
    transform: rotate(45deg);
  }

  .bottomLeft::after,
  .bottomRight::after {
    bottom: -9px;
    border-right: var(--edge);
    border-bottom: var(--edge);
    border-bottom-right-radius: 5px;
    clip-path: polygon(100% 0, 100% 100%, 0 100%);
  }

  .topLeft::after,
  .topRight::after {
    top: -9px;
    border-top: var(--edge);
    border-left: var(--edge);
    border-top-left-radius: 5px;
    clip-path: polygon(0 0, 100% 0, 0 100%);
  }

  .bottomLeft::after,
  .topLeft::after {
    left: 28px;
  }

  .bottomRight::after,
  .topRight::after {
    right: 28px;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: 32px;
    padding-right: 4px;
  }

  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--ink-faint);
  }

  .live .dot {
    background: var(--coral);
    box-shadow: 0 0 0 4px var(--coral-wash);
    animation: pulse 1.2s ease-in-out infinite;
  }

  .success {
    color: var(--lagoon-deep);
  }

  .success .dot {
    background: var(--lagoon);
  }

  .error {
    color: var(--coral-deep);
  }

  .error .dot {
    background: var(--coral);
  }

  .label {
    font-size: 16px;
    font-weight: 900;
    line-height: 1.3;
  }

  /* Messages from the backend start in lower case. */
  .label::first-letter {
    text-transform: uppercase;
  }

  .elapsed {
    color: var(--ink-soft);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    font-weight: 700;
  }

  .actions {
    display: flex;
    gap: 7px;
    margin-left: auto;
  }

  .action {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: none;
    border-radius: 11px;
    background: var(--canvas);
    color: var(--ink-soft);
  }

  .action:hover {
    color: var(--ink);
  }

  .finish,
  .finish:hover {
    background: var(--lagoon);
    box-shadow: 0 3px 0 var(--lagoon-base);
    color: var(--on-vivid);
  }

  .finish:active {
    box-shadow: 0 1px 0 var(--lagoon-base);
    transform: translateY(2px);
  }

  .text {
    overflow-y: auto;
    padding-right: 6px;
    scrollbar-width: none;
    font-size: 15px;
    font-weight: 600;
    line-height: 1.4;
    overflow-wrap: break-word;
  }

  /* Words the parrot has heard only once and may still correct. */
  .tentative,
  .placeholder {
    color: var(--ink-faint);
  }

  @keyframes pulse {
    50% {
      opacity: 0.45;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .live .dot {
      animation: none;
    }
  }
</style>
