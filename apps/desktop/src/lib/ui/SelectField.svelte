<!--
  A dropdown whose choice is saved right away. If the change is refused, the
  dropdown goes back to `value`.
-->
<script lang="ts">
  import { faChevronDown, type IconDefinition } from '@fortawesome/free-solid-svg-icons';
  import Icon from '@pirates-parrot/ui/Icon.svelte';

  interface Props {
    label: string;
    icon: IconDefinition;
    value: string;
    options: readonly { value: string; label: string }[];
    /** Saves the choice. Resolves to `false` if it was refused. */
    onSelect: (value: string) => Promise<boolean>;
  }

  let { label, icon, value, options, onSelect }: Props = $props();

  async function select(field: HTMLSelectElement) {
    if (!(await onSelect(field.value))) field.value = value;
  }
</script>

<label class="field">
  <span class="visually-hidden">{label}</span>
  <span class="icon"><Icon {icon} size={18} fixedWidth /></span>
  <select {value} onchange={(event) => void select(event.currentTarget)}>
    {#each options as option (option.value)}
      <option value={option.value}>{option.label}</option>
    {/each}
  </select>
  <span class="chevron"><Icon icon={faChevronDown} size={14} /></span>
</label>

<style>
  .field {
    position: relative;
    display: block;
  }

  select {
    width: 100%;
    height: 56px;
    padding: 0 46px 0 52px;
    border: 2px solid var(--line);
    border-radius: 16px;
    background: var(--surface);
    font-weight: 700;
    text-overflow: ellipsis;
    appearance: none;
    cursor: pointer;
  }

  select:hover {
    border-color: var(--lagoon);
  }

  .icon,
  .chevron {
    position: absolute;
    top: 0;
    display: grid;
    place-items: center;
    height: 56px;
    pointer-events: none;
  }

  .icon {
    left: 19px;
    color: var(--lagoon-deep);
  }

  .chevron {
    right: 19px;
    color: var(--ink-soft);
  }
</style>
