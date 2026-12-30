<!-- Status of the speech model, its download, and where it runs. -->
<script lang="ts">
  import { cancelModelInstall, installModel, loadModel } from '../lib/api/commands';
  import { errorMessage } from '../lib/api/errors';
  import type { EngineStatus } from '../lib/api/types';
  import { formatBytes } from '../lib/format';
  import Button from '../lib/ui/Button.svelte';
  import Keycaps from '../lib/ui/Keycaps.svelte';
  import VoyageProgress from '../lib/ui/VoyageProgress.svelte';

  interface Props {
    engine: EngineStatus;
    shortcut: string;
  }

  let { engine, shortcut }: Props = $props();

  let actionError = $state<string | null>(null);

  async function run(action: () => Promise<void>) {
    actionError = null;
    try {
      await action();
    } catch (error) {
      actionError = errorMessage(error);
    }
  }
</script>

<div class="status">
  {#if engine.state === 'notInstalled'}
    <p>
      Your parrot needs its ears before the voyage. Download the <strong>
        {engine.model.name}
      </strong>
      model ({formatBytes(engine.model.downloadBytes)}) once; it never leaves this computer.
    </p>
    <Button variant="primary" onclick={() => void run(installModel)}>Download model</Button>
  {:else if engine.state === 'installing'}
    {@const { downloaded, total } = engine.progress}
    <VoyageProgress fraction={downloaded / total} label="Downloading the speech model" />
    <p>Sailing in… {formatBytes(downloaded)} of {formatBytes(total)}</p>
    <Button onclick={() => void run(cancelModelInstall)}>Cancel</Button>
  {:else if engine.state === 'loading'}
    <p>The parrot is waking up…</p>
  {:else if engine.state === 'ready'}
    <p>
      <strong>Ready to sail.</strong> Press <Keycaps accelerator={shortcut} /> or click the parrot to
      start talking.
    </p>
  {:else if engine.state === 'installFailed'}
    <p class="failed">{engine.message}</p>
    <Button variant="primary" onclick={() => void run(installModel)}>Download again</Button>
  {:else}
    <p class="failed">
      The parrot couldn’t open its speech model. Try again and, if that doesn’t help, download it
      again.
    </p>
    <Button variant="link" onclick={() => void run(installModel)}>Download again</Button>
    <Button variant="primary" onclick={() => void run(loadModel)}>Try again</Button>
  {/if}
</div>

{#if actionError}
  <p class="failed" role="alert">{actionError}</p>
{/if}

{#if engine.state === 'notInstalled' || engine.state === 'ready'}
  <dl class="facts">
    <div>
      <dt>Model</dt>
      <dd>{engine.model.name}</dd>
    </div>
    <div>
      <dt>Runs on</dt>
      <dd>{engine.model.processor}</dd>
    </div>
  </dl>
  <p class="note">The parrot picks the most accurate model this computer can run while you talk.</p>
{/if}

<style>
  .status {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 16px;
    padding: 14px 16px;
    border: 1.5px dashed rgb(51 36 26 / 35%);
    border-radius: 10px;
    background: rgb(255 250 235 / 40%);
  }

  .status p {
    flex: 1 1 260px;
    margin: 0;
  }

  .failed {
    margin: 0;
    color: var(--scarlet);
    font-weight: 700;
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 12px 24px;
    margin: 0;
  }

  dt {
    color: var(--ink-soft);
    font-family: var(--font-print-caps);
    font-size: 15px;
  }

  dd {
    margin: 2px 0 0;
    font-weight: 700;
  }

  .note {
    margin: 0;
    color: var(--ink-soft);
    font-family: var(--font-print);
    font-size: 14px;
    font-style: italic;
  }
</style>
