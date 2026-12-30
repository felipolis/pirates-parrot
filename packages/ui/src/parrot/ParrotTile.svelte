<!-- One parrot of the crew on its colorful backdrop. It waves when pointed at. -->
<script lang="ts">
  import Parrot from './Parrot.svelte';
  import type { ParrotSkin } from './skins';

  interface Props {
    skin: ParrotSkin;
    size?: number;
  }

  let { skin, size = 112 }: Props = $props();

  let isPointedAt = $state(false);
</script>

<span
  class="tile"
  role="presentation"
  style:background={skin.backdrop}
  onpointerenter={() => (isPointedAt = true)}
  onpointerleave={() => (isPointedAt = false)}
>
  <Parrot {skin} mood={isPointedAt ? 'waving' : 'idle'} {size} />
  <span class="name">{skin.name}</span>
  <span class="tagline">{skin.tagline}</span>
</span>

<style>
  .tile {
    display: grid;
    justify-items: center;
    align-content: start;
    width: 100%;
    height: 100%;
    padding: 12px 10px 16px;
    border-radius: 24px;
    color: var(--on-vivid);
    text-align: center;
  }

  .name {
    margin-top: 6px;
    font-size: 16px;
    font-weight: 900;
    line-height: 1.25;
  }

  .tagline {
    margin-top: 2px;
    font-size: 13px;
    font-weight: 600;
    line-height: 1.3;
  }
</style>
