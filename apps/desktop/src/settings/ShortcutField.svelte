<!--
  Shows the global shortcut and records a new one. While recording, the
  current shortcut is suspended so pressing it does not start a dictation.
-->
<script lang="ts">
  import Keycaps from '@pirates-parrot/ui/Keycaps.svelte';
  import { resumeShortcut, suspendShortcut } from '../lib/api/commands';
  import { acceleratorFromEvent, shortcutKeys } from '../lib/shortcut';

  interface Props {
    accelerator: string;
    /** Saves the new shortcut. Resolves to `false` if it could not be registered. */
    onChange: (accelerator: string) => Promise<boolean>;
    /** Reports a failure to pause or restore the shortcut. */
    onError: (error: unknown) => void;
  }

  let { accelerator, onChange, onError }: Props = $props();

  let recording = $state(false);

  async function startRecording() {
    try {
      await suspendShortcut();
      recording = true;
    } catch (error) {
      onError(error);
    }
  }

  async function stopRecording(recorded: string | null) {
    if (!recording) return;
    recording = false;
    // Saving a different shortcut registers it; in every other case the
    // suspended one has to be put back.
    const saved = recorded !== null && recorded !== accelerator && (await onChange(recorded));
    if (saved) return;
    try {
      await resumeShortcut();
    } catch (error) {
      onError(error);
    }
  }

  function onKeyDown(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    const noModifiers = !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey;
    if (event.key === 'Escape' && noModifiers) {
      void stopRecording(null);
      return;
    }
    const recorded = acceleratorFromEvent(event);
    if (recorded) void stopRecording(recorded);
  }
</script>

<svelte:window onkeydown={onKeyDown} />

<button
  class="shortcut"
  class:recording
  onclick={() => void (recording ? stopRecording(null) : startRecording())}
  onblur={() => void stopRecording(null)}
>
  {#if recording}
    <span class="prompt">Press the new keys… <small>Esc to cancel</small></span>
  {:else}
    <Keycaps keys={shortcutKeys(accelerator)} size="large" />
    <span class="change">Change</span>
  {/if}
</button>

<style>
  .shortcut {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    width: 100%;
    min-height: 78px;
    padding: 12px 22px;
    border: 2px solid transparent;
    border-radius: var(--radius);
    background: var(--sun-wash);
    text-align: left;
    transition: border-color 120ms ease;
  }

  .shortcut:hover,
  .recording {
    border-color: var(--sun);
  }

  .recording {
    border-style: dashed;
  }

  .prompt {
    font-size: 18px;
    font-weight: 900;
  }

  small {
    display: block;
    color: var(--sun-deep);
    font-size: 14px;
    font-weight: 700;
  }

  .change {
    color: var(--sun-deep);
    font-weight: 800;
  }

  @media (prefers-reduced-motion: reduce) {
    .shortcut {
      transition: none;
    }
  }
</style>
