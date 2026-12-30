<!--
  A chunky button that sinks into its base when pressed. With `href` it is a
  link that looks the same.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** `danger` takes something away; `quiet` steps back. */
    variant?: 'primary' | 'secondary' | 'danger' | 'quiet';
    size?: 'medium' | 'large';
    /** Greys the button out while the work it starts is under way. */
    disabled?: boolean;
    href?: string;
    onclick?: () => void;
    children: Snippet;
  }

  let {
    variant = 'secondary',
    size = 'medium',
    disabled = false,
    href,
    onclick,
    children,
  }: Props = $props();
</script>

{#if href}
  <a class="button {variant} {size}" {href} {onclick}>{@render children()}</a>
{:else}
  <button class="button {variant} {size}" {disabled} {onclick}>{@render children()}</button>
{/if}

<style>
  .button {
    --base: var(--line);

    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 9px;
    min-height: 42px;
    padding: 0 20px;
    border: none;
    border-radius: 14px;
    background: var(--surface);
    box-shadow:
      inset 0 0 0 2px var(--line),
      0 4px 0 var(--base);
    color: var(--ink);
    font-size: 15px;
    font-weight: 800;
    text-decoration: none;
    white-space: nowrap;
    transition:
      transform 90ms ease,
      box-shadow 90ms ease,
      filter 120ms ease;
  }

  .large {
    min-height: 58px;
    padding: 0 28px;
    border-radius: 18px;
    font-size: 18px;
  }

  .primary {
    --base: var(--action-base);

    background: var(--action);
    box-shadow: 0 4px 0 var(--base);
    color: var(--on-action);
  }

  .danger {
    --base: var(--danger-base);

    background: var(--danger);
    box-shadow: 0 4px 0 var(--base);
    color: #fff;
  }

  .quiet {
    padding: 0 12px;
    background: none;
    box-shadow: none;
    color: var(--ink-soft);
  }

  .button:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .quiet:hover:not(:disabled) {
    color: var(--ink);
    filter: none;
  }

  .button:active:not(:disabled) {
    transform: translateY(3px);
  }

  .primary:active:not(:disabled),
  .danger:active:not(:disabled) {
    box-shadow: 0 1px 0 var(--base);
  }

  .secondary:active:not(:disabled) {
    box-shadow:
      inset 0 0 0 2px var(--line),
      0 1px 0 var(--base);
  }

  .button:disabled {
    cursor: progress;
    opacity: 0.55;
  }

  @media (prefers-reduced-motion: reduce) {
    .button {
      transition: none;
    }
  }
</style>
