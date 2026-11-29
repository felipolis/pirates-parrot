/** A release with the files the release workflow publishes, for the tests. */
import type { Release } from './release.ts';

export const DOWNLOADS = 'https://github.com/felipolis/pirates-parrot/releases/download/v0.2.0';

/** The file names of release 0.2.0, as tauri-action uploaded them. */
export const RELEASE: Release = {
  tag_name: 'v0.2.0',
  html_url: 'https://github.com/felipolis/pirates-parrot/releases/tag/v0.2.0',
  body: '## 0.2.0\n\n### Features\n\n* tabbed settings with a first-run guide',
  assets: [
    'Pirate.s.Parrot-0.2.0-1.x86_64.rpm',
    'Pirate.s.Parrot_0.2.0_aarch64.app.tar.gz',
    'Pirate.s.Parrot_0.2.0_aarch64.dmg',
    'Pirate.s.Parrot_0.2.0_amd64.AppImage',
    'Pirate.s.Parrot_0.2.0_amd64.deb',
    'Pirate.s.Parrot_0.2.0_x64-setup.exe',
    'Pirate.s.Parrot_0.2.0_x64.app.tar.gz',
    'Pirate.s.Parrot_0.2.0_x64.dmg',
    'Pirate.s.Parrot_0.2.0_x64_en-US.msi',
    'latest.json',
  ].map((name, index) => ({
    name,
    size: (index + 1) * 1_000_000,
    browser_download_url: `${DOWNLOADS}/${name}`,
  })),
};
