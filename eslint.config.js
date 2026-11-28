import js from '@eslint/js';
import astro from 'eslint-plugin-astro';
import svelte from 'eslint-plugin-svelte';
import { defineConfig, globalIgnores } from 'eslint/config';
import globals from 'globals';
import ts from 'typescript-eslint';

// One configuration for every JavaScript project of the repository.
export default defineConfig([
  globalIgnores(['**/dist/', '**/.astro/', '**/.wrangler/', 'target/', '**/src-tauri/', 'crates/']),
  js.configs.recommended,
  ts.configs.strict,
  svelte.configs.recommended,
  // The website's pages and sections.
  astro.configs.recommended,
  {
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
  },
  {
    files: ['**/*.svelte', '**/*.svelte.ts'],
    languageOptions: { parserOptions: { parser: ts.parser } },
  },
]);
