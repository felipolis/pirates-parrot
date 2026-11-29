/**
 * What each file of a release is, and who it is for. The website's download
 * buttons and the download guide in the release notes both read this list, so
 * they always describe the files the same way.
 */
import type { Release } from './release.ts';

/** One installer per system and processor the release workflow builds. */
export type Platform =
  'windows' | 'macos-apple-silicon' | 'macos-intel' | 'linux-appimage' | 'linux-deb' | 'linux-rpm';

export interface Installer {
  platform: Platform;
  /** Short name for a download link: "macOS (Intel)". */
  label: string;
  /** Who should download it, in plain words: "Mac with an Intel processor". */
  system: string;
  fileName: string;
  url: string;
  size: number;
}

interface InstallerKind {
  platform: Platform;
  label: string;
  system: string;
  /**
   * Matches the file names the release workflow (tauri-action) uploads. The
   * architecture is explicit, since a release may also carry ARM builds.
   */
  pattern: RegExp;
}

/** Every installer the release builds, in the order they are listed. */
const KINDS: readonly InstallerKind[] = [
  {
    platform: 'windows',
    label: 'Windows',
    system: 'Windows 10 or 11',
    pattern: /_x64-setup\.exe$/,
  },
  {
    platform: 'macos-apple-silicon',
    label: 'macOS (Apple silicon)',
    system: 'Mac with an Apple chip (M1 or newer)',
    pattern: /_aarch64\.dmg$/,
  },
  {
    platform: 'macos-intel',
    label: 'macOS (Intel)',
    system: 'Mac with an Intel processor',
    pattern: /_x64\.dmg$/,
  },
  {
    platform: 'linux-appimage',
    label: 'Linux (AppImage)',
    system: 'Any Linux distribution, as a single file',
    pattern: /_amd64\.AppImage$/,
  },
  {
    platform: 'linux-deb',
    label: 'Linux (Debian, Ubuntu)',
    system: 'Ubuntu, Debian, Linux Mint',
    pattern: /_amd64\.deb$/,
  },
  {
    platform: 'linux-rpm',
    label: 'Linux (Fedora)',
    system: 'Fedora, openSUSE',
    pattern: /\.x86_64\.rpm$/,
  },
];

/** The release's installers, in the order of `KINDS`. */
export function installersOf(release: Release): Installer[] {
  return KINDS.flatMap(({ pattern, ...kind }) => {
    const asset = release.assets.find((candidate) => pattern.test(candidate.name));
    return asset
      ? [{ ...kind, fileName: asset.name, url: asset.browser_download_url, size: asset.size }]
      : [];
  });
}

const BYTES_PER_MEGABYTE = 1024 * 1024;

/** A file size the way download links show it: "2.9 MB", "80 MB". */
export function formatSize(bytes: number): string {
  const megabytes = bytes / BYTES_PER_MEGABYTE;
  return `${megabytes < 10 ? megabytes.toFixed(1) : Math.round(megabytes).toString()} MB`;
}
