<!--
  A vertical menu of pages. Follows the WAI-ARIA tabs pattern: arrow keys, Home
  and End move between tabs, and only the selected tab is in the Tab order.
  Each tab controls the element with the id `<tab id>-panel`, which is labelled
  by `<tab id>-tab`.
-->
<script lang="ts" generics="T extends string">
  import type { IconDefinition } from '@fortawesome/free-solid-svg-icons';
  import Icon from '@pirates-parrot/ui/Icon.svelte';

  interface Props {
    tabs: readonly { id: T; label: string; icon: IconDefinition }[];
    selected: T;
    onSelect: (id: T) => void;
    label: string;
  }

  let { tabs, selected, onSelect, label }: Props = $props();

  let list = $state<HTMLElement>();

  /** Index of the tab a navigation key moves to, wrapping around the ends. */
  function targetIndex(key: string, current: number): number | null {
    const last = tabs.length - 1;
    switch (key) {
      case 'ArrowDown':
        return current === last ? 0 : current + 1;
      case 'ArrowUp':
        return current === 0 ? last : current - 1;
      case 'Home':
        return 0;
      case 'End':
        return last;
      default:
        return null;
    }
  }

  function onKeyDown(event: KeyboardEvent, current: number) {
    const index = targetIndex(event.key, current);
    const tab = index === null ? undefined : tabs[index];
    if (!tab) return;
    event.preventDefault();
    onSelect(tab.id);
    list?.querySelector<HTMLElement>(`#${tab.id}-tab`)?.focus();
  }
</script>

<div class="tabs" role="tablist" aria-orientation="vertical" aria-label={label} bind:this={list}>
  {#each tabs as tab, index (tab.id)}
    {@const active = tab.id === selected}
    <button
      id="{tab.id}-tab"
      class="tab"
      class:active
      role="tab"
      aria-selected={active}
      aria-controls="{tab.id}-panel"
      tabindex={active ? 0 : -1}
      onclick={() => onSelect(tab.id)}
      onkeydown={(event) => onKeyDown(event, index)}
    >
      <Icon icon={tab.icon} size={17} fixedWidth />
      {tab.label}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: grid;
    gap: 2px;
  }

  /* The menu lies on the parrot's vivid backdrop, which is the same by night. */
  .tab {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 42px;
    padding: 0 14px;
    border: none;
    border-radius: 14px;
    background: none;
    color: var(--on-vivid);
    font-weight: 800;
    text-align: left;
    transition: background-color 120ms ease;
  }

  .tab:hover {
    background: rgb(255 255 255 / 35%);
  }

  .active,
  .active:hover {
    background: #fff;
  }

  .tab:focus-visible {
    outline-color: var(--on-vivid);
  }

  @media (prefers-reduced-motion: reduce) {
    .tab {
      transition: none;
    }
  }
</style>
