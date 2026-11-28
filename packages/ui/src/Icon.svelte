<!--
  A Font Awesome Free icon, drawn as inline SVG in the current text color.
  Icons are imported individually from the Font Awesome Free packages
  (`@fortawesome/free-solid-svg-icons`, `@fortawesome/free-brands-svg-icons`),
  so only the ones in use are bundled.
-->
<script lang="ts">
  import type { IconDefinition } from '@fortawesome/fontawesome-common-types';

  interface Props {
    icon: IconDefinition;
    /** Height in pixels; the width follows the icon's proportions. */
    size?: number;
    /**
     * Centers the icon in a box 1.25 times as wide as it is tall, as Font
     * Awesome does by default, so icons in a row or a column line up.
     */
    fixedWidth?: boolean;
  }

  let { icon, size = 18, fixedWidth = false }: Props = $props();

  const width = $derived(icon.icon[0]);
  const height = $derived(icon.icon[1]);
  const paths = $derived([icon.icon[4]].flat());
</script>

<svg
  viewBox="0 0 {width} {height}"
  width={fixedWidth ? size * 1.25 : (size * width) / height}
  height={size}
  aria-hidden="true"
>
  {#each paths as path (path)}
    <path d={path} />
  {/each}
</svg>

<style>
  svg {
    flex: none;
    fill: currentColor;
  }
</style>
