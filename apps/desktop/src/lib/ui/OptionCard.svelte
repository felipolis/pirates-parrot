<!--
  A selectable card that behaves like a radio button. Place inside an element
  with role="radiogroup".
-->
<script lang="ts">
  import { faCheck, type IconDefinition } from '@fortawesome/free-solid-svg-icons';
  import Icon from '@pirates-parrot/ui/Icon.svelte';

  interface Props {
    title: string;
    description: string;
    icon: IconDefinition;
    selected: boolean;
    onSelect: () => void;
  }

  let { title, description, icon, selected, onSelect }: Props = $props();
</script>

<button class="option" class:selected role="radio" aria-checked={selected} onclick={onSelect}>
  <span class="icon"><Icon {icon} size={19} fixedWidth /></span>
  <span class="text">
    <span class="title">{title}</span>
    <span class="description">{description}</span>
  </span>
  <span class="mark" aria-hidden="true">
    {#if selected}<Icon icon={faCheck} size={12} />{/if}
  </span>
</button>

<style>
  .option {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    padding: 9px 16px 9px 10px;
    border: 2px solid var(--line);
    border-radius: var(--radius);
    background: var(--surface);
    text-align: left;
    transition:
      border-color 120ms ease,
      background-color 120ms ease;
  }

  .option:hover {
    border-color: var(--lagoon);
  }

  .selected {
    border-color: var(--lagoon);
    background: var(--lagoon-wash);
  }

  .icon {
    display: grid;
    flex: none;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: 13px;
    background: var(--lagoon-wash);
    color: var(--lagoon-deep);
  }

  .selected .icon {
    background: var(--surface);
  }

  .text {
    display: grid;
    flex: 1;
    gap: 1px;
  }

  .title {
    font-weight: 800;
  }

  .description {
    color: var(--ink-soft);
    font-size: 14px;
  }

  .mark {
    display: grid;
    flex: none;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 2px solid var(--line);
    border-radius: 50%;
    background: var(--surface);
    color: var(--on-vivid);
  }

  .selected .mark {
    border-color: var(--lagoon);
    background: var(--lagoon);
  }

  @media (prefers-reduced-motion: reduce) {
    .option {
      transition: none;
    }
  }
</style>
