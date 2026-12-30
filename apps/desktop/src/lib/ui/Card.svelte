<!-- A white card that groups what belongs together. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();
</script>

<div class="card">{@render children()}</div>

<style>
  .card {
    display: grid;
    gap: 16px;
    padding: 20px;
    border-radius: var(--radius);
    background: var(--surface);
    box-shadow: var(--shadow);
  }
</style>
