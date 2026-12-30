/**
 * Frees the disk of everything working on Pirate's Parrot generates or downloads: builds,
 * installed dependencies, the speech models, the app's cache and logs, and the caches of Tauri and
 * of the speech engine, which other projects share and fill again when they need them.
 *
 *   pnpm clean:all
 *
 * The script is not called `clean` because `pnpm ci` runs a script of that name before it
 * installs, and installing the dependencies must never delete the models.
 *
 * Only what is listed here is deleted. The app's settings and `.env` files stay, though git
 * ignores the latter too.
 */
import { existsSync, readdirSync, readFileSync, renameSync, rmSync, statfsSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../', import.meta.url));
const TAURI = join(ROOT, 'apps', 'desktop', 'src-tauri');

/** Folders that are generated wherever in the repository they appear. */
const GENERATED = new Set(['node_modules', 'target', 'engine-libs', 'dist', '.astro', '.wrangler']);

const BYTES_PER_GB = 1024 ** 3;

function generatedIn(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name !== '.git')
    .flatMap((entry) => {
      const path = join(folder, entry.name);
      return GENERATED.has(entry.name) ? [path] : generatedIn(path);
    });
}

/**
 * What the app and its build tools keep outside the repository. Tauri's path API says where. The app's
 * folder is shared by the development version and an installed one.
 */
function userFolders(): string[] {
  const { identifier } = JSON.parse(readFileSync(join(TAURI, 'tauri.conf.json'), 'utf8')) as {
    identifier: string;
  };
  const home = homedir();
  switch (process.platform) {
    case 'win32': {
      const local = process.env.LOCALAPPDATA ?? join(home, 'AppData', 'Local');
      // The speech engine builds in `tcs`, through short links that keep its paths within the
      // length Windows accepts.
      return [join(local, identifier), join(local, 'tauri'), join(local, 'tcs')];
    }
    case 'darwin': {
      const library = join(home, 'Library');
      return [
        // The settings live in the same folder as the models here, so only the models go.
        join(library, 'Application Support', identifier, 'models'),
        join(library, 'Caches', identifier),
        join(library, 'Logs', identifier),
        join(library, 'Caches', 'tauri'),
      ];
    }
    default: {
      const data = process.env.XDG_DATA_HOME ?? join(home, '.local', 'share');
      const cache = process.env.XDG_CACHE_HOME ?? join(home, '.cache');
      return [join(data, identifier), join(cache, identifier), join(cache, 'tauri')];
    }
  }
}

/**
 * Deletes a folder, whole or not at all: Windows refuses to rename one with a file in use, so an
 * app left open never loses half of its files.
 */
function remove(folder: string): void {
  const doomed = `${folder}.deleting`;
  // Left behind when an earlier run was interrupted.
  rmSync(doomed, { recursive: true, force: true });
  if (existsSync(folder)) {
    renameSync(folder, doomed);
    rmSync(doomed, { recursive: true });
    console.log(`Deleted ${folder}`);
  }
}

function freeBytes(): number {
  const disk = statfsSync(ROOT);
  return disk.bavail * disk.bsize;
}

const folders = [...generatedIn(ROOT), join(TAURI, 'gen'), ...userFolders()];

const before = freeBytes();
const failures: string[] = [];
for (const folder of folders) {
  try {
    remove(folder);
  } catch (error) {
    failures.push(`${folder}: ${error instanceof Error ? error.message : String(error)}`);
  }
}
console.log(`\nFreed ${((freeBytes() - before) / BYTES_PER_GB).toFixed(1)} GB.`);

if (failures.length > 0) {
  console.error(`\nCould not delete:\n${failures.map((failure) => `  ${failure}`).join('\n')}`);
  console.error("Close Pirate's Parrot, its dev server and your editor, then run this again.");
  process.exitCode = 1;
}
