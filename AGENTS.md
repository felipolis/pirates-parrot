# Agent guide

Instructions for AI coding agents (and a useful checklist for humans) working on Pirate's
Parrot. Read [README.md](README.md) first for what the app does, the project layout and the
commands.

## The quality bar

This project values clean, readable, professional code over speed of delivery. These rules are
not optional:

- **Fix root causes, never symptoms.** No workarounds, hacks, magic delays (`sleep` to "wait for
  things to settle"), retries that hide a bug, or special cases for one reported input. If the
  right fix is larger than the task, say so instead of patching around it.
- **Never silence a tool.** Don't add `#[allow(...)]`, `eslint-disable`, `@ts-ignore`,
  `@ts-expect-error`, `as any`, `svelte-ignore` or `--no-verify` to make a check pass. Fix the
  code. If a suppression is truly justified, it needs a comment explaining why, and the change
  must call it out.
- **Never swallow errors.** No empty `catch`, `.catch(() => {})`, `let _ =` on a `Result`, or
  `unwrap_or_default()` that hides a failure. Handle the error, propagate it, or log it with
  context at the right level, and surface failures the user must know about in the UI.
- **No dead code or leftovers.** Delete unused functions, exports, CSS classes, theme tokens,
  dependencies and files, along with commented-out code. Don't leave `TODO`s behind; finish the
  work or say what is missing.
- **Keep the structure.** Put code where its responsibility lives (see below), one concern per
  module or component. Don't create catch-all `utils`/`helpers` files.
- **Write for the next reader.** Clear names over comments; comments explain _why_, not what.
  Every Rust module starts with a `//!` doc comment, and public items get `///` docs. Keep
  comments true when the code changes.
- **Stay in scope.** Change what the task needs. Don't reformat, rename or "improve" unrelated
  code in the same change.
- **Write Conventional Commits.** Releases and the changelog are generated from commit messages
  (`feat:`, `fix:`, `docs:`, `refactor:`, `ci:`, `chore:`…; `!` marks a breaking change).
  Never bump versions or create release tags by hand; see _Commits and releases_ in the README.
  Versions belong to the desktop app: commits that only touch `apps/site/` never trigger a release.

## Architecture rules

- **`crates/parrot-core`** is the speech engine: audio capture, recognition, model download and
  installation. It must not depend on Tauri or know about windows or UI.
- **`apps/desktop/src-tauri`** is the desktop shell: windows, tray and menus, global shortcut,
  clipboard and paste, settings, and the commands and events the frontend uses. Window code
  lives in `src-tauri/src/windows/`, one module per window.
- **`apps/desktop/src`** is the Svelte frontend. Screens live in `widget/` and `settings/`,
  reusable pieces in `lib/ui/`, and the backend bridge in `lib/api/`.
- **`packages/ui`** (`@pirates-parrot/ui`) holds the Svelte pieces the app and the website
  share: the mascot and its skins, `Icon` and `Waves`. They take everything through props and
  never touch the backend bridge, so the drawing has a single source.
- **`apps/site`** is the presentation website, a separate Astro project in the same pnpm
  workspace. It imports nothing from the desktop app; what they share comes from `packages/ui`.
- **The repository root is only the workspace**: shared tooling (ESLint, Prettier, the base
  `tsconfig`), the Rust workspace and the version catalog in `pnpm-workspace.yaml`. A
  dependency used by more than one project takes its version from that catalog (`catalog:`).
- **The backend owns all state.** The frontend renders it from `get_snapshot` plus events, and
  changes it only through commands. Never duplicate backend state or logic in the frontend.
- **The bridge is typed on both sides.** When a command, event or serialized type changes in
  Rust, update `apps/desktop/src/lib/api/types.ts`, `commands.ts` and `events.ts` in the same
  change.
- **Privacy is a feature.** Audio and text never leave the machine. The only network access of
  the app is the model download in `parrot-core`, verified against a pinned SHA-256. Don't add
  telemetry, analytics, remote fonts or any other network call, to the app or the website.
- **No database.** Persistent state is small JSON files written atomically through
  `persistence::JsonFile`.
- **The widget never takes focus.** Clicking the parrot must leave keyboard focus in the app the
  user is dictating into.

## Stack conventions

Follow the official guidance of each tool; when in doubt, check its documentation instead of
guessing.

### Rust

- The edition and the minimum Rust version are set once, in `[workspace.package]` of
  [`Cargo.toml`](Cargo.toml); write code for that edition. Move to a new edition with
  `cargo fix --edition` across the whole workspace, never crate by crate.
- Must pass `cargo fmt` and `cargo clippy --workspace --all-targets -- -D warnings`. Workspace
  lints forbid `unsafe` code.
- Errors are typed enums built with `thiserror`, one per crate (`parrot_core::Error`,
  `AppError`). No `unwrap`/`expect` on paths that can fail at runtime; reserve them for real
  invariants and explain the invariant.
- Never block the async runtime. Long or blocking work (model loading, downloads, finishing a
  dictation) runs in `spawn_blocking` or on its own thread.
- Unit tests live next to the code in a `#[cfg(test)] mod tests`. Add tests for logic that can
  be tested without hardware (layout math, parsing, state transitions).
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) for naming and
  public APIs.

### Tauri 2

- Commands that create or show windows must be `async`; synchronous commands that do so deadlock
  on Windows.
- Grant the minimum permissions in `apps/desktop/src-tauri/capabilities/` and keep the CSP in
  `tauri.conf.json` strict. Window labels must match the capability file.
- Prefer official Tauri plugins over hand-written platform code.
- The app icon comes from `apps/desktop/src-tauri/icons/icon.svg`; regenerate the platform
  icons as its header comment describes instead of editing them by hand.
- `productName` is written with the typographic apostrophe (`Pirate’s Parrot`). The ASCII `'`
  breaks the script Tauri generates for the Windows (NSIS) installer.

### Svelte 5 and TypeScript

- Use runes only: `$state`, `$derived`, `$effect`, `$props` and snippets. No legacy syntax
  (`export let`, `$:`, `<slot>`, `createEventDispatcher`) and no Svelte stores for app state.
- Prefer `$derived` over `$effect`. Every `$effect` that starts a timer, listener or
  subscription returns its cleanup.
- TypeScript is strict; type everything that crosses the bridge.
- Styles are scoped to their component and use the theme tokens in
  `apps/desktop/src/styles/base.css` (colors, fonts, radii) instead of new hard-coded values;
  add a token when a new color is needed. Only illustration details, such as the mascot's eyes,
  keep fixed colors. Keep both light and dark themes working.
- Keep the UI accessible: real `<button>`s for actions, labels for every control, and respect
  `prefers-reduced-motion` for animations.
- Icons are Font Awesome Free definitions from `@fortawesome/free-solid-svg-icons` (and
  `free-brands-svg-icons` for logos), drawn by `Icon.svelte` from `packages/ui`, in the app and
  on the website alike. Don't add other icon sets.
- UI text is in English and follows the pirate theme without hurting clarity.

### Astro (the website)

- The site is static (`output: 'static'`): pages render to HTML at build time, and data such
  as the latest release is read then. No server routes, adapters or on-request rendering.
- Write sections as `.astro` components. Ship JavaScript only where the browser is needed: an
  interactive piece is a small Svelte 5 component hydrated with a `client:*` directive (the
  dictation demo and the download buttons today). Svelte components without one render as
  plain HTML, as the parrots do. Props passed to an island must be serializable.
- Read browser APIs (`navigator`, `matchMedia`) only in the browser: in `onMount`, or with
  `MediaQuery` from `svelte/reactivity`, so the static HTML stays valid without them.
- Environment variables are declared in the `env.schema` of `astro.config.ts` and read from
  `astro:env/server`, never from `process.env`.
- `compressHTML` is `true`, which keeps HTML's whitespace rules: a line break between a word
  and a tag is a space. Don't switch back to the JSX default, which drops it.
- Style with scoped `<style>` blocks and the tokens in `apps/site/src/styles/global.css`, which
  mirror the app's theme. Fonts are bundled through the `@fontsource` packages imported in
  `layouts/Page.astro`, so the site never calls a font service.
- Icons are bundled with the site through `Icon.svelte`. Never load them from a CDN, and keep
  the Font Awesome attribution in the footer.
- Motion stays gentle and always respects `prefers-reduced-motion`. Use the shared `reveal`
  class from `global.css` for scroll-in effects instead of new scroll scripts.
- Type-check with `astro check`. The root ESLint configuration lints the site too, with
  `eslint-plugin-astro` and `eslint-plugin-svelte`.
- Copy is in English, plain and specific. No filler, buzzwords or claims the app can't back up.

### Dependencies

- Add a dependency only when it clearly beats writing the code, is well maintained and has a
  compatible license. Explain the choice in the change.
- Commit `Cargo.lock` and `pnpm-lock.yaml` with dependency changes. Use `pnpm`, never `npm` or
  `yarn`.

## Before you finish

Run every check and make sure it passes with zero warnings:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm format:check
pnpm lint
pnpm check
pnpm --filter @pirates-parrot/site build
```

Then:

- For anything visible, run the app with `pnpm tauri dev` and confirm the change works,
  including error states, in both the widget and the settings window when relevant. For the
  website, check it with `pnpm --filter @pirates-parrot/site dev` at desktop and phone widths.
- Update [README.md](README.md) when behavior, setup or commands change.
- Report honestly what was verified and what was not (for example macOS and Linux, which may
  not be testable locally).
