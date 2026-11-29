<!--
  The app's version and its updates: look for a newer version now, install the
  one found (which restarts the app), and choose whether to look on its own.
-->
<script lang="ts">
  import { checkForUpdate, installUpdate } from '../lib/api/commands';
  import { errorMessage } from '../lib/api/errors';
  import type { AvailableUpdate } from '../lib/api/types';
  import Button from '../lib/ui/Button.svelte';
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
    if (update) return `Version ${update.version} is ready. Installing it restarts the parrot.`;
    if (activity === 'upToDate') return 'You’re sailing the latest version.';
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
      problem = `Couldn’t reach the harbor: ${errorMessage(error)}`;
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
      problem = `The update didn’t make it aboard: ${errorMessage(error)}`;
      activity = 'idle';
    }
  }
</script>

<Section title="Pirate’s Parrot" description="Free and open source under the MIT license.">
  <p class="version">Version {version}</p>
</Section>

<Section title="Updates" description={status}>
  <div class="action">
    {#if update}
      <Button variant="primary" disabled={activity === 'installing'} onclick={() => void install()}>
        {activity === 'installing' ? 'Updating…' : 'Restart to update'}
      </Button>
    {:else}
      <Button disabled={activity === 'checking'} onclick={() => void check()}>
        {activity === 'checking' ? 'Looking…' : 'Check now'}
      </Button>
    {/if}
  </div>
  <div class="choices" role="radiogroup" aria-label="Looking for updates">
    <OptionCard
      title="Look on its own"
      description="A few times a day the parrot asks GitHub for its latest version. Nothing you say is sent."
      selected={checkAutomatically}
      onSelect={() => onCheckAutomaticallyChange(true)}
    />
    <OptionCard
      title="Only when I ask"
      description="Use the button above whenever you like."
      selected={!checkAutomatically}
      onSelect={() => onCheckAutomaticallyChange(false)}
    />
  </div>
</Section>

<style>
  .version {
    margin: 0;
    color: var(--ink-soft);
    font-weight: 700;
  }

  .action {
    display: flex;
  }

  .choices {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 10px;
  }
</style>
