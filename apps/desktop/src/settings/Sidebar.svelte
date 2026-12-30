<!--
  The left side of the settings window, in the color that suits the parrot: the
  app's name, how the speech model is doing, the menu and the parrot itself.
-->
<script lang="ts">
  import type { Mood } from '@pirates-parrot/ui/mood';
  import Parrot from '@pirates-parrot/ui/Parrot.svelte';
  import type { ParrotSkin } from '@pirates-parrot/ui/skins';
  import type { Snippet } from 'svelte';

  interface Props {
    skin: ParrotSkin;
    mood: Mood;
    status: string;
    tone: 'good' | 'pending' | 'bad';
    /** The menu, absent while there is nowhere else to go. */
    menu?: Snippet;
  }

  let { skin, mood, status, tone, menu }: Props = $props();
</script>

<aside class="sidebar" style:--backdrop={skin.backdrop}>
  <header>
    <h1>Pirate’s Parrot</h1>
    <span class="status {tone}">{status}</span>
  </header>
  {@render menu?.()}
  <div class="parrot">
    <Parrot {skin} {mood} size={menu ? 210 : 240} />
  </div>
</aside>

<style>
  .sidebar {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 20px;
    overflow: hidden;
    padding: 26px 18px 0;
    background: var(--backdrop);
    color: var(--on-vivid);
    transition: background-color 300ms ease;
    user-select: none;
  }

  header {
    display: grid;
    justify-items: start;
    gap: 10px;
    padding: 0 8px;
  }

  h1 {
    font-size: 27px;
    white-space: nowrap;
  }

  .status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 4px 12px 5px 10px;
    border-radius: 999px;
    background: rgb(255 255 255 / 55%);
    font-size: 13px;
    font-weight: 800;
  }

  .status::before {
    content: '';
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--dot);
  }

  .good {
    --dot: var(--good);
  }

  .pending {
    --dot: var(--pending);
  }

  .bad {
    --dot: var(--danger);
  }

  /* A little hill for the parrot to stand on. */
  .parrot {
    display: grid;
    justify-items: center;
    margin-top: auto;
    padding-bottom: 14px;
  }

  .parrot::before {
    content: '';
    position: absolute;
    bottom: -128px;
    left: 50%;
    width: 420px;
    height: 190px;
    border-radius: 50%;
    background: rgb(255 255 255 / 40%);
    transform: translateX(-50%);
  }

  .parrot > :global(*) {
    position: relative;
  }

  @media (prefers-reduced-motion: reduce) {
    .sidebar {
      transition: none;
    }
  }
</style>
