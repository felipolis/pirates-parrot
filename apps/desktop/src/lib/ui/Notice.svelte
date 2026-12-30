<!-- Something went wrong, said where the user is looking. -->
<script lang="ts">
  import { faTriangleExclamation } from '@fortawesome/free-solid-svg-icons';
  import Icon from '@pirates-parrot/ui/Icon.svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();
</script>

<div class="notice" role="alert">
  <Icon icon={faTriangleExclamation} size={17} />
  <p>{@render children()}</p>
</div>

<style>
  .notice {
    display: flex;
    align-items: flex-start;
    gap: 11px;
    padding: 13px 16px;
    border-radius: var(--radius-small);
    background: var(--coral-wash);
    color: var(--coral-deep);
    font-weight: 700;
  }

  .notice > :global(svg) {
    flex: none;
    margin-top: 2px;
  }

  p {
    overflow-wrap: anywhere;
  }

  /* Messages from the backend start in lower case. */
  p::first-letter {
    text-transform: uppercase;
  }
</style>
