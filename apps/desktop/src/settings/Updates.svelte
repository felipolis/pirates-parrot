<!--
  The app's version and its updates: look for a newer version now, install the
  one found (which restarts the app), and choose whether to look on its own.
-->
<script lang="ts">
  import { faArrowsRotate, faHand } from '@fortawesome/free-solid-svg-icons';
  import Button from '@pirates-parrot/ui/Button.svelte';
  import { checkForUpdate, installUpdate } from '../lib/api/commands';
  import { errorMessage } from '../lib/api/errors';
  import type { AvailableUpdate } from '../lib/api/types';
  import Card from '../lib/ui/Card.svelte';
  import OptionCard from '../lib/ui/OptionCard.svelte';
  import Section from '../lib/ui/Section.svelte';

  interface Props {
    version: string;
    /** The newer version the backend found, if any. */
    update: AvailableUpdate | null;
    checkAutomatically: boolean;
    onCheckAutomaticallyChange: (checkAutomatically: boolean) => void;
  }

  let { version, update, checkAutomatically, onCheckAutomaticallyChange }: Props = $props();

  /** What this window is doing about updates right now. */
  let activity = $state<'idle' | 'checking' | 'upToDate' | 'installing'>('idle');
  /** What went wrong with the last check or install, ready to show. */
  let problem = $state<string | null>(null);

  const status = $derived.by(() => {
    if (problem) return problem;
    if (update) return `Version ${update.version} is out. Installing it restarts the parrot.`;
    if (activity === 'upToDate') return 'You have the latest version.';
    return 'New versions are signed and come from the parrot’s releases on GitHub.';
  });

  async function check() {
    activity = 'checking';
    problem = null;
    try {
      // A version found here also reaches `update` through the backend event.
      const found = await checkForUpdate();
      activity = found ? 'idle' : 'upToDate';
    } catch (error) {
      problem = `Couldn’t look for updates: ${errorMessage(error)}`;
      activity = 'idle';
    }
  }

  async function install() {
    activity = 'installing';
    problem = null;
    try {
      // On success the app restarts, so this window goes away.
      await installUpdate();
    } catch (error) {
      problem = `The update didn’t install: ${errorMessage(error)}`;
      activity = 'idle';
    }
  }
</script>

<Section title="About" description="Free and open source, under the MIT license.">
  <Card>
    <div class="version">
      <div>
        <h3>Version {version}</h3>
        <p>{status}</p>
      </div>
      {#if update}
        <Button
          variant="primary"
          disabled={activity === 'installing'}
          onclick={() => void install()}
        >
          {activity === 'installing' ? 'Updating…' : 'Restart to update'}
        </Button>
      {:else}
        <Button disabled={activity === 'checking'} onclick={() => void check()}>
          {activity === 'checking' ? 'Looking…' : 'Check now'}
        </Button>
      {/if}
    </div>
  </Card>
  <div class="choices" role="radiogroup" aria-label="Looking for updates">
    <OptionCard
      icon={faArrowsRotate}
      title="Look for updates on its own"
      description="Asks GitHub a few times a day. Nothing you say is sent."
      selected={checkAutomatically}
      onSelect={() => onCheckAutomaticallyChange(true)}
    />
    <OptionCard
      icon={faHand}
      title="Only when I ask"
      description="Use the button above whenever you like."
      selected={!checkAutomatically}
      onSelect={() => onCheckAutomaticallyChange(false)}
    />
  </div>
  <p class="credits">
    Speech recognition by Cohere Transcribe 2, running on this computer with transcribe.cpp.
  </p>
</Section>

<style>
  .version {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    padding-bottom: 4px;
  }

  h3 {
    font-size: 18px;
  }

  .version p {
    margin-top: 2px;
    color: var(--ink-soft);
  }

  .choices {
    display: grid;
    gap: 10px;
  }

  .credits {
    color: var(--ink-soft);
    font-size: 13px;
  }
</style>
