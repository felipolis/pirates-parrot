// The latest published release of the desktop app, read from GitHub when the
// site is built. The release workflow rebuilds the site whenever a new version
// is published, so the download links are always current.

import { installersOf, parseRelease, versionOf, type Installer } from '@pirates-parrot/releases';
import { GITHUB_TOKEN } from 'astro:env/server';
import { REPOSITORY } from './repository';

export interface Release {
  version: string;
  url: string;
  installers: Installer[];
}

/**
 * The latest release, or `null` while none has been published. Any other
 * failure stops the build, so a broken page is never deployed.
 */
export async function getLatestRelease(): Promise<Release | null> {
  const response = await fetch(`https://api.github.com/repos/${REPOSITORY}/releases/latest`, {
    headers: {
      Accept: 'application/vnd.github+json',
      'X-GitHub-Api-Version': '2022-11-28',
      ...(GITHUB_TOKEN ? { Authorization: `Bearer ${GITHUB_TOKEN}` } : {}),
    },
  });
  if (response.status === 404) return null;
  if (!response.ok) {
    throw new Error(`GitHub answered ${response.status} when asked for the latest release.`);
  }

  const release = parseRelease(await response.json());
  return { version: versionOf(release), url: release.html_url, installers: installersOf(release) };
}
