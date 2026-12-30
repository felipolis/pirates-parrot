<!-- A chunky progress bar with its percentage. -->
<script lang="ts">
  interface Props {
    /** Progress in 0..1. */
    fraction: number;
    label: string;
  }

  let { fraction, label }: Props = $props();

  const percent = $derived(Math.round(fraction * 100));
</script>

<div class="progress">
  <div
    class="track"
    role="progressbar"
    aria-label={label}
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={percent}
  >
    <div class="fill" style:width="{fraction * 100}%"></div>
  </div>
  <span class="percent" aria-hidden="true">{percent}%</span>
</div>

<style>
  .progress {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .track {
    flex: 1;
    height: 20px;
    overflow: hidden;
    border-radius: 999px;
    background: var(--lagoon-wash);
  }

  /* Never narrower than it is tall, so it starts out as a dot. */
  .fill {
    min-width: 20px;
    height: 100%;
    border-radius: inherit;
    background: var(--lagoon);
    box-shadow: inset 0 -5px 0 rgb(12 111 105 / 25%);
    transition: width 300ms ease;
  }

  .percent {
    min-width: 2.6em;
    font-family: var(--font-display);
    font-size: 22px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  @media (prefers-reduced-motion: reduce) {
    .fill {
      transition: none;
    }
  }
</style>
