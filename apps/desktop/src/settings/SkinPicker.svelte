<!-- The crew: a gallery with one tile per parrot. -->
<script lang="ts">
  import { faCheck } from '@fortawesome/free-solid-svg-icons';
  import Icon from '@pirates-parrot/ui/Icon.svelte';
  import ParrotTile from '@pirates-parrot/ui/ParrotTile.svelte';
  import { SKINS } from '@pirates-parrot/ui/skins';

  interface Props {
    selected: string;
    onSelect: (skin: string) => void;
  }

  let { selected, onSelect }: Props = $props();
</script>

<div class="crew" role="radiogroup" aria-label="Parrot">
  {#each SKINS as skin (skin.id)}
    {@const chosen = skin.id === selected}
    <button
      class="member"
      class:chosen
      role="radio"
      aria-checked={chosen}
      onclick={() => onSelect(skin.id)}
    >
      <ParrotTile {skin} />
      {#if chosen}
        <span class="mark" aria-hidden="true"><Icon icon={faCheck} size={14} /></span>
      {/if}
    </button>
  {/each}
</div>

<style>
  .crew {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }

  /* Tiles of an incomplete last row grow to fill it. */
  .member {
    position: relative;
    flex: 1 1 158px;
    padding: 0;
    border: none;
    border-radius: 24px;
    background: none;
    transition: transform 140ms ease;
  }

  .member:hover {
    transform: translateY(-3px);
  }

  .chosen {
    box-shadow:
      0 0 0 3px var(--canvas),
      0 0 0 6px var(--ink);
  }

  .mark {
    position: absolute;
    top: 12px;
    right: 12px;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    background: #fff;
    color: var(--on-vivid);
  }

  @media (prefers-reduced-motion: reduce) {
    .member {
      transition: none;
    }
  }
</style>
