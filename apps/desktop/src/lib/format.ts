/** Formats a file size, e.g. `529 MB` or `2.35 GB`. */
export function formatBytes(bytes: number): string {
  return bytes < 1_000_000_000
    ? `${Math.round(bytes / 1_000_000)} MB`
    : `${(bytes / 1_000_000_000).toFixed(2)} GB`;
}
