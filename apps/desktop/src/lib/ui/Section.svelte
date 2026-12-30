<!-- One part of a settings page: a heading, a line of explanation and controls. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    description?: string;
    children: Snippet;
  }

  let { title, description, children }: Props = $props();
</script>

<section>
  <header>
    <h2>{title}</h2>
    {#if description}
      <p>{description}</p>
    {/if}
  </header>
  {@render children()}
</section>

<style>
  section {
    display: grid;
    gap: 14px;
  }

  h2 {
    font-size: 26px;
  }

  header p {
    margin-top: 4px;
    color: var(--ink-soft);
  }
</style>
