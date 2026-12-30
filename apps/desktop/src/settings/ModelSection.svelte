<!--
  The speech model on this computer: its download, how it is doing and, once
  installed, its removal.
-->
<script lang="ts">
  import {
    faCircleCheck,
    faDownload,
    faMicrochip,
    faTrashCan,
  } from '@fortawesome/free-solid-svg-icons';
  import Button from '@pirates-parrot/ui/Button.svelte';
  import Icon from '@pirates-parrot/ui/Icon.svelte';
  import Keycaps from '@pirates-parrot/ui/Keycaps.svelte';
  import { cancelModelInstall, installModel, loadModel, removeModel } from '../lib/api/commands';
  import { errorMessage } from '../lib/api/errors';
  import type { EngineStatus } from '../lib/api/types';
  import { formatBytes } from '../lib/format';
  import { shortcutKeys } from '../lib/shortcut';
  import Card from '../lib/ui/Card.svelte';
  import Notice from '../lib/ui/Notice.svelte';
  import ProgressBar from '../lib/ui/ProgressBar.svelte';

  interface Props {
    engine: EngineStatus;
    shortcut: string;
  }

  let { engine, shortcut }: Props = $props();

  let actionError = $state<string | null>(null);
  /** Where the removal stands: it is confirmed first, since it means another download. */
  let removal = $state<'none' | 'confirming' | 'removing'>('none');

  async function run(action: () => Promise<void>) {
    actionError = null;
    try {
      await action();
    } catch (error) {
      actionError = errorMessage(error);
    }
  }

  async function remove() {
    removal = 'removing';
    await run(removeModel);
    removal = 'none';
  }
</script>

{#if actionError}
  <Notice>{actionError}</Notice>
{/if}

{#if engine.state === 'notInstalled'}
  <Card>
    <div>
      <h3>One download and you’re set</h3>
      <p class="soft">
        The parrot understands you with a speech model that lives on this computer. You download it
        once, and after that it works without internet.
      </p>
    </div>
    <dl class="facts">
      <div>
        <dt>Model</dt>
        <dd>{engine.model.name}</dd>
      </div>
      <div>
        <dt>Size</dt>
        <dd>{formatBytes(engine.model.downloadBytes)}</dd>
      </div>
      <div>
        <dt>Runs on</dt>
        <dd>{engine.model.processor}</dd>
      </div>
    </dl>
    <div class="actions">
      <Button variant="primary" onclick={() => void run(installModel)}>
        <Icon icon={faDownload} size={16} /> Download model
      </Button>
    </div>
  </Card>
{:else if engine.state === 'installing'}
  {@const { downloaded, total } = engine.progress}
  <Card>
    <h3>Downloading the speech model</h3>
    <ProgressBar fraction={downloaded / total} label="Downloading the speech model" />
    <div class="split">
      <p class="soft">{formatBytes(downloaded)} of {formatBytes(total)}</p>
      <Button onclick={() => void run(cancelModelInstall)}>Cancel</Button>
    </div>
  </Card>
{:else if engine.state === 'loading' && removal !== 'removing'}
  <Card>
    <h3>Waking up…</h3>
    <p class="soft">The parrot is opening its speech model. It takes a few seconds.</p>
  </Card>
{:else if engine.state === 'ready'}
  <Card>
    <div class="ready">
      <span class="badge"><Icon icon={faCircleCheck} size={26} /></span>
      <div>
        <h3>Ready when you are</h3>
        <p class="soft">
          Press <Keycaps keys={shortcutKeys(shortcut)} /> or click the parrot, and talk.
        </p>
      </div>
    </div>
  </Card>
  <Card>
    <div class="model">
      <span class="badge chip"><Icon icon={faMicrochip} size={24} /></span>
      <div>
        <h3>{engine.model.name}</h3>
        <p class="soft">
          {formatBytes(engine.model.downloadBytes)} on this computer · runs on {engine.model
            .processor}
        </p>
      </div>
    </div>
    <p class="soft">
      It’s the most accurate model this computer can run while you talk, picked for you.
    </p>
    {#if removal === 'none'}
      <div class="actions">
        <Button onclick={() => (removal = 'confirming')}>
          <Icon icon={faTrashCan} size={15} /> Remove from this computer
        </Button>
      </div>
    {:else}
      <div class="confirm" role="group" aria-labelledby="confirm-removal">
        <p id="confirm-removal">
          <strong>Remove the model and free {formatBytes(engine.model.downloadBytes)}?</strong>
          The parrot can’t write for you until you download it again.
        </p>
        <div class="actions">
          <Button variant="danger" disabled={removal === 'removing'} onclick={() => void remove()}>
            {removal === 'removing' ? 'Removing…' : 'Yes, remove it'}
          </Button>
          <Button
            variant="quiet"
            disabled={removal === 'removing'}
            onclick={() => (removal = 'none')}
          >
            Keep it
          </Button>
        </div>
      </div>
    {/if}
  </Card>
{:else if engine.state === 'installFailed'}
  <Card>
    <h3>The download didn’t finish</h3>
    <Notice>{engine.message}</Notice>
    <div class="actions">
      <Button variant="primary" onclick={() => void run(installModel)}>Download again</Button>
    </div>
  </Card>
{:else if engine.state === 'loadFailed'}
  <Card>
    <h3>The model won’t open</h3>
    <p class="soft">Try again and, if that doesn’t help, download it once more.</p>
    <div class="actions">
      <Button variant="primary" onclick={() => void run(loadModel)}>Try again</Button>
      <Button onclick={() => void run(installModel)}>Download again</Button>
    </div>
  </Card>
{/if}

<style>
  h3 {
    font-size: 18px;
  }

  .soft {
    margin-top: 2px;
    color: var(--ink-soft);
  }

  .actions,
  .split {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    padding-bottom: 4px;
  }

  .split {
    justify-content: space-between;
  }

  .ready,
  .model {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .badge {
    display: grid;
    flex: none;
    place-items: center;
    width: 54px;
    height: 54px;
    border-radius: 17px;
    background: var(--lagoon-wash);
    color: var(--lagoon-deep);
  }

  .chip {
    background: var(--sun-wash);
    color: var(--sun-deep);
  }

  .facts {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 14px 16px;
    border-radius: var(--radius-small);
    background: var(--canvas);
  }

  .facts div {
    display: flex;
    justify-content: space-between;
    gap: 16px;
  }

  dt {
    color: var(--ink-soft);
  }

  dd {
    margin: 0;
    font-weight: 800;
    text-align: right;
  }

  .confirm {
    display: grid;
    gap: 14px;
    padding: 16px;
    border-radius: 16px;
    background: var(--coral-wash);
  }

  .confirm strong {
    display: block;
    font-weight: 800;
  }
</style>
