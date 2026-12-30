<!-- A keyboard shortcut drawn as a row of chunky keys. -->
<script lang="ts">
  interface Props {
    /** What each key says, such as `['Ctrl', 'Shift', 'Space']`. */
    keys: readonly string[];
    size?: 'small' | 'large';
  }

  let { keys, size = 'small' }: Props = $props();
</script>

<span class="keycaps {size}">
  {#each keys as key, index (index)}
    <kbd>{key}</kbd>
  {/each}
</span>

<style>
  .keycaps {
    display: inline-flex;
    gap: 5px;
    vertical-align: middle;
  }

  .large {
    gap: 8px;
  }

  kbd {
    display: inline-grid;
    place-items: center;
    min-width: 28px;
    height: 27px;
    padding: 0 9px;
    border: 1.5px solid var(--line);
    border-radius: 9px;
    background: var(--surface);
    box-shadow: 0 2.5px 0 var(--line);
    color: var(--ink);
    font-family: var(--font-body);
    font-size: 13px;
    font-weight: 800;
    line-height: 1;
  }

  .large kbd {
    min-width: 48px;
    height: 46px;
    padding: 0 16px;
    border-width: 2px;
    border-radius: 14px;
    box-shadow: 0 4px 0 var(--line);
    font-size: 17px;
  }
</style>
