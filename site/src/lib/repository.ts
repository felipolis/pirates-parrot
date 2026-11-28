// The GitHub repository the site links to and takes its downloads from.

import { GITHUB_REPOSITORY } from 'astro:env/server';

const REPOSITORY_PATTERN = /^[\w.-]+\/[\w.-]+$/;

if (!REPOSITORY_PATTERN.test(GITHUB_REPOSITORY)) {
  throw new Error(`GITHUB_REPOSITORY must be owner/name, not "${GITHUB_REPOSITORY}".`);
}

/** The repository as `owner/name`. */
export const REPOSITORY = GITHUB_REPOSITORY;

export const REPOSITORY_URL = `https://github.com/${REPOSITORY}`;

export const RELEASES_URL = `${REPOSITORY_URL}/releases`;
