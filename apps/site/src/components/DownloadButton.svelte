<!--
  The main call to action: the installer for the visitor's system, picked in
  the browser. The static HTML links to the release page until then.
-->
<script lang="ts">
  import type { IconDefinition } from '@fortawesome/fontawesome-common-types';
  import { faApple, faLinux, faWindows } from '@fortawesome/free-brands-svg-icons';
  import { faDownload } from '@fortawesome/free-solid-svg-icons';
  import Button from '@pirates-parrot/ui/Button.svelte';
  import Icon from '@pirates-parrot/ui/Icon.svelte';
  import { onMount, type Snippet } from 'svelte';
  import { formatSize, type Installer, type Platform } from '@pirates-parrot/releases';
  import type { Release } from '../lib/release';
  import { detectVisitorOs, type OperatingSystem } from '../lib/visitor-os';

  interface Props {
    release: Release | null;
    repositoryUrl: string;
    /** Shown next to the button, such as a link to the source code. */
    children?: Snippet;
  }

  let { release, repositoryUrl, children }: Props = $props();

  interface Offer {
    system: string;
    icon: IconDefinition;
    /** Offered on the button. */
    main: Platform;
    /** Offered as links below it, for the same system. */
    others: Platform[];
  }

  const OFFERS: Record<OperatingSystem, Offer> = {
    windows: { system: 'Windows', icon: faWindows, main: 'windows', others: [] },
    // Browsers do not reveal the processor, and new Macs use Apple silicon.
    macos: { system: 'macOS', icon: faApple, main: 'macos-apple-silicon', others: ['macos-intel'] },
    linux: {
      system: 'Linux',
      icon: faLinux,
      main: 'linux-appimage',
      others: ['linux-deb', 'linux-rpm'],
    },
  };

  // Unknown while the page is rendered at build time; read once in the browser.
  let os = $state<OperatingSystem | null>(null);
  onMount(() => {
    os = detectVisitorOs();
  });

  function findInstaller(platform: Platform): Installer | undefined {
    return release?.installers.find((installer) => installer.platform === platform);
  }

  const offer = $derived(os ? OFFERS[os] : null);
  const main = $derived(offer ? findInstaller(offer.main) : undefined);
  const others = $derived(
    (offer?.others ?? []).flatMap((platform) => findInstaller(platform) ?? []),
  );
</script>

<div class="download">
  {#if release}
    <div class="actions">
      <Button href={main?.url ?? release.url} variant="primary" size="large">
        <Icon icon={main && offer ? offer.icon : faDownload} size={20} fixedWidth />
        {main && offer ? `Download for ${offer.system}` : 'Download'}
      </Button>
      {@render children?.()}
    </div>
    <p class="meta">
      Version {release.version}
      {#if main}· {formatSize(main.size)}{/if}
      {#each others as installer (installer.platform)}
        · <a href={installer.url}>{installer.label}</a>
      {/each}
      · <a href={release.url}>All platforms</a>
    </p>
  {:else}
    <div class="actions">
      <Button href={repositoryUrl} variant="primary" size="large">Follow it on GitHub</Button>
      {@render children?.()}
    </div>
    <p class="meta">The first release is on its way.</p>
  {/if}
</div>

<style>
  .download {
    display: grid;
    justify-items: center;
    gap: 16px;
    text-align: center;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 14px;
  }

  .meta {
    font-size: 15px;
    font-weight: 600;
  }
</style>
