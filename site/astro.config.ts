import svelte from '@astrojs/svelte';
import { defineConfig, envField } from 'astro/config';

export default defineConfig({
  // A static site: `astro build` writes plain HTML, CSS and JS to `dist/`,
  // which Cloudflare serves as is.
  output: 'static',
  // Compress with HTML's own whitespace rules. The default JSX rules drop the
  // line break between a word and the next tag, which Prettier freely adds.
  compressHTML: true,
  integrations: [svelte()],
  env: {
    schema: {
      // Repository the site links to and takes its downloads from, as
      // owner/name. GitHub Actions sets it; see `.env.example` for local runs.
      GITHUB_REPOSITORY: envField.string({ context: 'server', access: 'secret' }),
      // Raises GitHub's API rate limit while building.
      GITHUB_TOKEN: envField.string({ context: 'server', access: 'secret', optional: true }),
    },
  },
});
