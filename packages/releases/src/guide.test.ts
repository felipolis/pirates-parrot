import { describe, expect, it } from 'vitest';

import { DOWNLOADS, RELEASE } from './fixtures.ts';
import { downloadGuide, withDownloadGuide } from './guide.ts';
import { installersOf } from './installers.ts';

const LINKS = { installHelp: 'https://github.com/felipolis/pirates-parrot#download' };

describe('downloadGuide', () => {
  const guide = downloadGuide(installersOf(RELEASE), LINKS);

  it('names, in plain words, the system each installer is for', () => {
    expect(guide).toContain(
      `| Mac with an Intel processor | [Pirate.s.Parrot_0.2.0_x64.dmg](${DOWNLOADS}/Pirate.s.Parrot_0.2.0_x64.dmg) | 7.6 MB |`,
    );
    expect(guide).toContain('| Windows 10 or 11 | [Pirate.s.Parrot_0.2.0_x64-setup.exe]');
    expect(guide).toContain('| Ubuntu, Debian, Linux Mint | [Pirate.s.Parrot_0.2.0_amd64.deb]');
  });

  it('lists only installers', () => {
    expect(guide).not.toContain('.tar.gz');
    expect(guide).not.toContain('.msi');
  });

  it('points at the first-launch steps', () => {
    expect(guide).toContain('[Download](https://github.com/felipolis/pirates-parrot#download)');
  });

  it('mentions the website only when it has an address', () => {
    expect(guide).not.toContain('The website');
    expect(downloadGuide([], { ...LINKS, site: 'https://parrot.example' })).toContain(
      '[The website](https://parrot.example)',
    );
  });
});

describe('withDownloadGuide', () => {
  const guide = downloadGuide(installersOf(RELEASE), LINKS);

  it('puts the guide above the changelog', () => {
    const notes = withDownloadGuide(RELEASE.body ?? '', guide);

    expect(notes.indexOf('Which file do I download?')).toBeLessThan(notes.indexOf('## 0.2.0'));
  });

  it('replaces an earlier guide instead of adding a second one', () => {
    const once = withDownloadGuide(RELEASE.body ?? '', guide);
    const twice = withDownloadGuide(once, guide);

    expect(twice).toBe(once);
  });
});
