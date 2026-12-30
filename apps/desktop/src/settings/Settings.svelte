<!--
  The settings window: a menu beside one page per subject. While the speech model
  is missing, a short guide takes their place. Every change is saved immediately.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { AppState } from '../lib/app-state.svelte';
  import { listLanguages, listMicrophones, updateSettings } from '../lib/api/commands';
  import { errorMessage } from '../lib/api/errors';
  import type {
    InputDevice,
    LanguageOption,
    OutputMode,
    Settings,
    ShortcutMode,
  } from '../lib/api/types';
  import {
    faBrain,
    faCircleInfo,
    faCopy,
    faCrow,
    faEarthAmericas,
    faHandPointer,
    faKeyboard,
    faMicrophone,
    faMicrophoneLines,
    faPaste,
    faWalkieTalkie,
    type IconDefinition,
  } from '@fortawesome/free-solid-svg-icons';
  import type { Mood } from '@pirates-parrot/ui/mood';
  import { skinById } from '@pirates-parrot/ui/skins';
  import Notice from '../lib/ui/Notice.svelte';
  import OptionCard from '../lib/ui/OptionCard.svelte';
  import Section from '../lib/ui/Section.svelte';
  import SelectField from '../lib/ui/SelectField.svelte';
  import Tabs from '../lib/ui/Tabs.svelte';
  import ModelSection from './ModelSection.svelte';
  import ShortcutField from './ShortcutField.svelte';
  import Sidebar from './Sidebar.svelte';
  import SkinPicker from './SkinPicker.svelte';
  import Updates from './Updates.svelte';
  import Welcome from './Welcome.svelte';

  interface Choice<T> {
    value: T;
    title: string;
    description: string;
    icon: IconDefinition;
  }

  const TABS = [
    { id: 'model', label: 'Speech model', icon: faBrain },
    { id: 'listening', label: 'Listening', icon: faMicrophoneLines },
    { id: 'shortcut', label: 'Shortcut', icon: faKeyboard },
    { id: 'crew', label: 'The crew', icon: faCrow },
    { id: 'about', label: 'About', icon: faCircleInfo },
  ] as const;

  type TabId = (typeof TABS)[number]['id'];

  const SHORTCUT_MODES: Choice<ShortcutMode>[] = [
    {
      value: 'toggle',
      title: 'Press to start, press to stop',
      description: 'Best for longer prompts.',
      icon: faHandPointer,
    },
    {
      value: 'hold',
      title: 'Hold while talking',
      description: 'Like a walkie-talkie. Let go to finish.',
      icon: faWalkieTalkie,
    },
  ];

  const OUTPUT_MODES: Choice<OutputMode>[] = [
    {
      value: 'copyAndPaste',
      title: 'Paste where I’m typing',
      description: 'Right into your terminal or chat box. Copied too.',
      icon: faPaste,
    },
    {
      value: 'copy',
      title: 'Copy to clipboard',
      description: 'Paste it yourself, wherever you like.',
      icon: faCopy,
    },
  ];

  const app = new AppState();
  let languages = $state<LanguageOption[]>([]);
  /** Connected microphones, or `null` until they have been listed once. */
  let microphones = $state<InputDevice[] | null>(null);
  /** The last thing that went wrong on this page, shown in a banner. */
  let pageError = $state<string | null>(null);
  let tab = $state<TabId>('model');
  /** Whether the first-run guide is shown; decided once the state is loaded. */
  let welcoming = $state(false);

  const skin = $derived(skinById(app.settings?.parrot));
  /** The saved microphone when it is not connected, so the field can say so. */
  const missingMicrophone = $derived(
    microphones &&
      app.settings?.microphone &&
      !microphones.some((m) => m.id === app.settings?.microphone)
      ? app.settings.microphone
      : null,
  );
  const microphoneOptions = $derived([
    { value: '', label: 'System default' },
    ...(microphones ?? []).map(({ id, name }) => ({ value: id, label: name })),
    ...(missingMicrophone
      ? [{ value: missingMicrophone, label: 'Saved microphone (not connected)' }]
      : []),
  ]);
  const languageOptions = $derived(
    languages.map(({ code, name }) => ({ value: code, label: name })),
  );
  const status = $derived(engineSummary());
  const mood = $derived(currentMood());

  onMount(() => {
    const connection = app.connect().then(
      (disconnect) => {
        welcoming = app.engine.state === 'notInstalled' || app.engine.state === 'installing';
        return disconnect;
      },
      (error: unknown) => {
        showError(error);
        return null;
      },
    );
    listLanguages().then((list) => (languages = list), showError);
    void refreshMicrophones();

    // Microphones come and go; refresh whenever the window regains focus.
    const onFocus = () => void refreshMicrophones();
    window.addEventListener('focus', onFocus);
    return () => {
      window.removeEventListener('focus', onFocus);
      void connection.then((disconnect) => disconnect?.());
    };
  });

  function showError(error: unknown) {
    pageError = errorMessage(error);
  }

  async function refreshMicrophones() {
    try {
      microphones = await listMicrophones();
    } catch (error) {
      showError(error);
    }
  }

  /** The save in progress; the next one waits for it. */
  let lastSave: Promise<boolean> = Promise.resolve(true);

  /**
   * Saves a change and reports whether it was accepted. Errors are shown in a
   * banner. Saves run one after another, each on top of what the previous one
   * stored, so two quick changes never overwrite each other.
   */
  function save(change: Partial<Settings>): Promise<boolean> {
    lastSave = lastSave.then(() => apply(change));
    return lastSave;
  }

  async function apply(change: Partial<Settings>): Promise<boolean> {
    if (!app.settings) return false;
    try {
      app.settings = await updateSettings({ ...app.settings, ...change });
      pageError = null;
      return true;
    } catch (error) {
      showError(error);
      return false;
    }
  }

  function currentMood(): Mood {
    if (status.tone === 'bad') return 'sorry';
    if (app.phase === 'listening') return 'listening';
    if (app.engine.state === 'ready') return 'idle';
    return welcoming ? 'waving' : 'sleeping';
  }

  function engineSummary(): { label: string; tone: 'good' | 'pending' | 'bad' } {
    switch (app.engine.state) {
      case 'ready':
        return { label: 'Ready', tone: 'good' };
      case 'installing':
        return { label: 'Downloading', tone: 'pending' };
      case 'loading':
        return { label: 'Waking up', tone: 'pending' };
      case 'notInstalled':
        return { label: 'Needs its model', tone: 'pending' };
      case 'installFailed':
      case 'loadFailed':
        return { label: 'Needs a hand', tone: 'bad' };
    }
  }
</script>

{#snippet menu()}
  <Tabs tabs={TABS} selected={tab} onSelect={(id) => (tab = id)} label="Settings" />
{/snippet}

<div class="window">
  <Sidebar
    {skin}
    {mood}
    status={status.label}
    tone={status.tone}
    menu={welcoming ? undefined : menu}
  />

  <main>
    {#if pageError}
      <Notice>{pageError}</Notice>
    {/if}

    {#if app.settings}
      {@const settings = app.settings}
      {#if welcoming}
        <div class="page">
          <Welcome
            engine={app.engine}
            shortcut={settings.shortcut}
            onError={showError}
            onDone={() => (welcoming = false)}
          />
        </div>
      {:else}
        <div class="page" id="{tab}-panel" role="tabpanel" aria-labelledby="{tab}-tab">
          {#if tab === 'model'}
            <Section
              title="Speech model"
              description="How the parrot understands you. Nothing you say leaves this computer."
            >
              <ModelSection engine={app.engine} shortcut={settings.shortcut} />
            </Section>
          {:else if tab === 'listening'}
            <Section title="Language" description="What you speak to your parrot.">
              <SelectField
                label="Language"
                icon={faEarthAmericas}
                value={settings.language}
                options={languageOptions}
                onSelect={(language) => save({ language })}
              />
              <p class="hint">Automatic detection works it out every time you talk.</p>
            </Section>
            <Section title="Microphone" description="Where it listens to you.">
              <SelectField
                label="Microphone"
                icon={faMicrophone}
                value={settings.microphone ?? ''}
                options={microphoneOptions}
                onSelect={(microphone) => save({ microphone: microphone || null })}
              />
              {#if missingMicrophone}
                <p class="hint">
                  Your saved microphone isn’t connected. Plug it in or pick another.
                </p>
              {/if}
            </Section>
          {:else if tab === 'shortcut'}
            <Section title="Shortcut" description="Works in any app, any time.">
              <ShortcutField
                accelerator={settings.shortcut}
                onChange={(shortcut) => save({ shortcut })}
                onError={showError}
              />
              {#if app.shortcutProblem}
                <Notice>{app.shortcutProblem}. Try another combination.</Notice>
              {/if}
              <div class="choices" role="radiogroup" aria-label="Shortcut behavior">
                {#each SHORTCUT_MODES as { value, ...choice } (value)}
                  <OptionCard
                    {...choice}
                    selected={settings.shortcutMode === value}
                    onSelect={() => void save({ shortcutMode: value })}
                  />
                {/each}
              </div>
            </Section>
            <Section title="When you finish" description="Where your words go.">
              <div class="choices" role="radiogroup" aria-label="Output">
                {#each OUTPUT_MODES as { value, ...choice } (value)}
                  <OptionCard
                    {...choice}
                    selected={settings.output === value}
                    onSelect={() => void save({ output: value })}
                  />
                {/each}
              </div>
            </Section>
          {:else if tab === 'crew'}
            <Section title="The crew" description="Pick who keeps you company on the desktop.">
              <SkinPicker selected={skin.id} onSelect={(parrot) => void save({ parrot })} />
            </Section>
          {:else}
            <Updates
              version={app.version}
              update={app.update}
              checkAutomatically={settings.checkForUpdates}
              onCheckAutomaticallyChange={(checkForUpdates) => void save({ checkForUpdates })}
            />
          {/if}
        </div>
      {/if}
    {/if}
  </main>
</div>

<style>
  .window {
    display: grid;
    grid-template-columns: 264px 1fr;
    height: 100vh;
  }

  /* The scrollbar's room is always kept, so pages never shift sideways. */
  main {
    display: grid;
    align-content: start;
    gap: 18px;
    overflow-y: auto;
    padding: 24px 22px 24px 34px;
    scrollbar-gutter: stable;
  }

  .page {
    display: grid;
    gap: 24px;
  }

  .choices {
    display: grid;
    gap: 10px;
  }

  .hint {
    color: var(--ink-soft);
    font-size: 14px;
  }
</style>
