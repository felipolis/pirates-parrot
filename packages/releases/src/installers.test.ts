import { describe, expect, it } from 'vitest';

import { RELEASE } from './fixtures.ts';
import { formatSize, installersOf } from './installers.ts';
import { parseRelease, versionOf } from './release.ts';

describe('installersOf', () => {
  it('finds one installer per platform, in a fixed order', () => {
    expect(installersOf(RELEASE).map((installer) => installer.fileName)).toEqual([
      'Pirate.s.Parrot_0.2.0_x64-setup.exe',
      'Pirate.s.Parrot_0.2.0_aarch64.dmg',
      'Pirate.s.Parrot_0.2.0_x64.dmg',
      'Pirate.s.Parrot_0.2.0_amd64.AppImage',
      'Pirate.s.Parrot_0.2.0_amd64.deb',
      'Pirate.s.Parrot-0.2.0-1.x86_64.rpm',
    ]);
  });

  it('leaves out update bundles, the MSI and the update manifest', () => {
    const names = installersOf(RELEASE).map((installer) => installer.fileName);

    expect(names.some((name) => /\.tar\.gz$|\.msi$|\.json$/.test(name))).toBe(false);
  });

  it('skips platforms the release has no file for', () => {
    const windowsOnly = {
      ...RELEASE,
      assets: RELEASE.assets.filter((asset) => asset.name.endsWith('-setup.exe')),
    };

    expect(installersOf(windowsOnly).map((installer) => installer.platform)).toEqual(['windows']);
  });
});

describe('formatSize', () => {
  it('keeps one decimal for small files and rounds larger ones', () => {
    expect(formatSize(7_741_065)).toBe('7.4 MB');
    expect(formatSize(94_177_784)).toBe('90 MB');
  });
});

describe('releases', () => {
  it('reads the version from the tag', () => {
    expect(versionOf(RELEASE)).toBe('0.2.0');
  });

  it('rejects a payload that is not a release', () => {
    expect(() => parseRelease({ message: 'Not Found' })).toThrow(/unexpected shape/);
  });
});
