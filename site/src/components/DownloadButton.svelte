<!--
  The main call to action: the installer for the visitor's system, picked in
  the browser. The static HTML links to the release page until then.
-->
<script lang="ts">
  import type { IconDefinition } from '@fortawesome/fontawesome-common-types';
  import { faApple, faLinux, faWindows } from '@fortawesome/free-brands-svg-icons';
  import { faDownload } from '@fortawesome/free-solid-svg-icons';
  import Icon from '@pirates-parrot/ui/Icon.svelte';
  import { onMount, type Snippet } from 'svelte';
  import type { Download, Platform, Release } from '../lib/release';
  import { detectVisitorOs, type OperatingSystem } from '../lib/visitor-os';

  interface Props {
    release: Release | null;
    repositoryUrl: string;
    align?: 'start' | 'center';
    /** Shown next to the button, such as a link to the source code. */
    children?: Snippet;
  }

  let { release, repositoryUrl, align = 'start', children }: Props = $props();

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

  function findDownload(platform: Platform): Download | undefined {
    return release?.downloads.find((download) => download.platform === platform);
  }

  function formatMegabytes(bytes: number): string {
    return `${Math.round(bytes / 1_000_000)} MB`;
  }

  const offer = $derived(os ? OFFERS[os] : null);
  const main = $derived(offer ? findDownload(offer.main) : undefined);
  const others = $derived(
    (offer?.others ?? []).flatMap((platform) => findDownload(platform) ?? []),
  );
</script>

<div class="download {align}">
  {#if release}
    <div class="actions">
      <a class="button" href={main?.url ?? release.url}>
        <Icon icon={main && offer ? offer.icon : faDownload} size={19} fixedWidth />
        {main && offer ? `Download for ${offer.system}` : 'Download'}
      </a>
      {@render children?.()}
    </div>
    <p class="meta">
      Version {release.version}
      {#if main}· {formatMegabytes(main.sizeBytes)}{/if}
      {#each others as download (download.platform)}
        · <a href={download.url}>{download.label}</a>
      {/each}
      · <a href={release.url}>All platforms</a>
    </p>
  {:else}
    <div class="actions">
      <a class="button" href={repositoryUrl}>Follow it on GitHub</a>
      {@render children?.()}
    </div>
    <p class="meta">The first release is on its way.</p>
  {/if}
</div>

<style>
  .download {
    display: grid;
    gap: 14px;
  }

  .start {
    justify-items: start;
  }

  .center {
    justify-items: center;
    text-align: center;
  }

  .center .actions {
    justify-content: center;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 14px;
  }

  .button {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    min-height: 54px;
    padding: 0 28px;
    border-radius: 999px;
    background: linear-gradient(
      var(--brass-light),
      color-mix(in srgb, var(--brass-light) 70%, var(--brass))
    );
    box-shadow:
      0 3px 0 var(--brass-dark),
      0 12px 28px color-mix(in srgb, var(--brass-light) 18%, transparent);
    color: var(--ink);
    font-size: 17px;
    font-weight: 800;
    text-decoration: none;
    transition:
      transform 120ms ease,
      box-shadow 120ms ease;
  }

  .button:hover {
    transform: translateY(-2px);
    box-shadow:
      0 5px 0 var(--brass-dark),
      0 16px 34px color-mix(in srgb, var(--brass-light) 26%, transparent);
  }

  .button:active {
    transform: translateY(2px);
    box-shadow: 0 1px 0 var(--brass-dark);
  }

  .meta {
    color: var(--foam-soft);
    font-size: 14px;
  }

  .meta a {
    color: var(--foam);
    text-underline-offset: 3px;
  }

  @media (prefers-reduced-motion: reduce) {
    .button {
      transition: none;
    }
  }
</style>
