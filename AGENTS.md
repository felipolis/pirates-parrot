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
- **Measure before you claim.** Check the official documentation or the dependency's source
  before saying something works or doesn't, and back behavior changes with a test or a
  measurement. Say plainly what you could not verify.
- **Never silence a tool.** Don't add `#[allow(...)]`, `eslint-disable`, `@ts-ignore`,
  `@ts-expect-error`, `as any`, `svelte-ignore` or `--no-verify` to make a check pass. Fix the
  code. If a suppression is truly justified, it needs a comment explaining why, and the change
  must call it out.
- **Never swallow errors.** No empty `catch`, `.catch(() => {})`, `let _ =` on a `Result`, or
  `unwrap_or_default()` that hides a failure. Handle the error, propagate it, or log it with
  context at the right level, and surface failures the user must know about in the UI. The one
  exception is a result that cannot matter, such as a send to a channel that only closes during
  teardown; it gets a comment saying so.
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
  Versions belong to the desktop app: commits that only touch `apps/site/` never trigger a
  release.

## Architecture rules

- **`crates/parrot-core`** is the speech engine: audio capture, recognition, model download and
  installation. It must not depend on Tauri or know about windows or UI.
- **`apps/desktop/src-tauri`** is the desktop shell: windows, tray and menus, global shortcut,
  clipboard and paste, settings, updates, and the commands and events the frontend uses. Window
  code lives in `src-tauri/src/windows/`, one module per window.
- **`apps/desktop/src`** is the Svelte frontend. Screens live in `widget/` and `settings/`,
  reusable pieces in `lib/ui/`, and the backend bridge in `lib/api/`.
- **`apps/site`** is the presentation website, a separate Astro project in the same pnpm
  workspace. It imports nothing from the desktop app; what they share lives in `packages/`.
- **`packages/ui`** (`@pirates-parrot/ui`) holds the Svelte pieces the app and the website
  share: the theme, the mascot and its skins, the app icon, `Button`, `Keycaps` and `Icon`. They
  take everything through props and never touch the backend bridge, so each has a single source.
- **`packages/releases`** (`@pirates-parrot/releases`) says what each release file is and who
  it is for. The site's download buttons and the download guide that `tools/release/` writes
  into every release read it, so they never disagree.
- **The repository root is only the workspace**: shared tooling (ESLint, Prettier, the base
  `tsconfig`), the Rust workspace, scripts in `tools/` and the version catalog in
  `pnpm-workspace.yaml`. A dependency used by more than one project takes its version from that
  catalog (`catalog:`).
- **The backend owns all state.** The frontend renders it from `get_snapshot` plus events, and
  changes it only through commands. Never duplicate backend state or logic in the frontend.
- **The bridge is typed on both sides.** When a command, event or serialized type changes in
  Rust, update `apps/desktop/src/lib/api/types.ts`, `commands.ts` and `events.ts` in the same
  change.
- **Settings survive version changes.** Every field of `Settings` has a default, so files from
  older versions load. Choice fields fall back on their own when a value is unknown, so a
  downgrade resets one field, not all of them. Never rename or remove a serialized value
  without handling the old one.
- **Privacy is a feature.** Audio and text never leave the machine. The app makes exactly two
  kinds of network request: the model download in `parrot-core`, verified against a pinned
  SHA-256, and the update check against GitHub Releases, which the user can turn off and which
  only accepts signed updates. The website reads GitHub only while it is built. Don't add
  telemetry, analytics, remote fonts or any other network call, to the app or the website.
- **No database.** Persistent state is small JSON files written atomically through
  `persistence::JsonFile`.
- **The widget never takes focus.** Clicking the parrot must leave keyboard focus in the app the
  user is dictating into.

## One design system

The app, the website and the README show the same product with the same look: a sunny bay in
flat, vivid colors, white cards, chunky lettering and the parrots acting in every scene. It
lives in `packages/ui`: `theme.css` holds the colors, fonts and shapes, next to the parrot and
the shared pieces. The app's `base.css` adds only its dark theme, the site's `global.css` only
what a web page needs.

- Flat color only: no outlines around shapes, textures or glossy gradients. Large titles use
  the display font (`h1`, `h2`), everything else Nunito.
- The illustrations and the parrots come from one hand. New art follows the existing one and is
  stored as WebP with a transparent background; never redraw a parrot as SVG or CSS.

- When a change touches the UI of the app or the site, check whether the other one and the
  README now disagree with it: copy that describes old behavior, a screenshot in `docs/media/` that no longer matches. Update them in the same
  change.
- A new color goes into `theme.css` as a token, and into the app's dark theme if it has to
  change at night.
- Screenshots never show personal data: no real transcripts, names or file paths.

## Stack conventions

Follow the official guidance of each tool; when in doubt, check its documentation instead of
guessing.

### Rust

- The edition and the minimum Rust version are set once, in `[workspace.package]` of
  [`Cargo.toml`](Cargo.toml); write code for that edition. Move to a new edition with
  `cargo fix --edition` across the whole workspace, never crate by crate.
- Must pass `pnpm verify:rust`: rustfmt, and clippy with every warning denied. Workspace lints
  forbid `unsafe` code.
- Errors are typed enums built with `thiserror`, one per crate (`parrot_core::Error`,
  `AppError`). No `unwrap`/`expect` on paths that can fail at runtime; reserve them for real
  invariants and explain the invariant.
- Never block the async runtime. Long or blocking work (model loading, downloads, deleting
  files, enumerating devices, finishing a dictation) runs in `spawn_blocking` or on its own
  thread, including inside async commands.
- Unit tests live next to the code in a `#[cfg(test)] mod tests`. Add tests for logic that can
  be tested without hardware (layout math, parsing, state transitions).
- The recognizer's settings in `speech.rs` and `transcriber.rs` (the padding, the pauses, how
  often to listen again) were measured against real recordings; their comments say why. Change
  them only with a new measurement, made with the `transcribe_wav` example.
- `repetition.rs` only removes a phrase that cannot have been repeated on purpose. A new word in
  its lists needs a test with a sentence that repeats it for real and stays as it was.
- The speech engine's libraries ship next to the app on Windows and Linux: `build.rs` collects
  them in `engine-libs/`, and `tauri.windows.conf.json` and `tauri.linux.conf.json` put them in
  the installers.
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) for naming and
  public APIs.

### Tauri 2

- Commands that create or show windows must be `async`; synchronous commands that do so deadlock
  on Windows. The same goes for event handlers (menu clicks, plugin callbacks): open windows from
  them through the async runtime, as `windows::settings::open_soon` does.
- Grant the minimum permissions in `apps/desktop/src-tauri/capabilities/` (today only listening
  to events, and dragging the widget) and keep the CSP in `tauri.conf.json` strict. Window
  labels must match the capability file.
- Prefer official Tauri plugins over hand-written platform code.
- Updates come from `tauri-plugin-updater` and are installed only when the user asks. Release
  builds sign them with the key in the `TAURI_SIGNING_PRIVATE_KEY` secret, whose public half is
  in `tauri.conf.json`. Never commit the private key.
- The app icon comes from `packages/ui/src/icon.png`. After changing it, run
  `pnpm tauri icon ../../packages/ui/src/icon.png` and keep only the files `tauri.conf.json`
  lists; never edit those by hand.
- `productName` is written with the typographic apostrophe (`Pirate’s Parrot`). The ASCII `'`
  breaks the script Tauri generates for the Windows (NSIS) installer.

### Svelte 5 and TypeScript

- Use runes only: `$state`, `$derived`, `$effect`, `$props` and snippets. No legacy syntax
  (`export let`, `$:`, `<slot>`, `createEventDispatcher`) and no Svelte stores for app state.
- Prefer `$derived` over `$effect`. Every `$effect` that starts a timer, listener or
  subscription returns its cleanup.
- TypeScript is strict; type everything that crosses the bridge.
- Styles are scoped to their component and use the theme tokens instead of new hard-coded
  values; add a token when a new color is needed. Keep both light and dark themes of the app working.
- Keep the UI accessible: real `<button>`s for actions, labels for every control, live regions
  only for what is worth announcing, and respect `prefers-reduced-motion` for animations and
  transitions.
- Icons are Font Awesome Free definitions from `@fortawesome/free-solid-svg-icons` (and
  `free-brands-svg-icons` for logos), drawn by `Icon.svelte` from `packages/ui`, in the app and
  on the website alike. Don't add other icon sets.
- Logic that can be tested without a browser or the app, such as `packages/releases`, has
  Vitest tests next to the code (`*.test.ts`), run by `pnpm test`.
- UI text is in English and has a light pirate accent that never gets in the way of
  clarity.

### Astro (the website)

- The site is static (`output: 'static'`): pages render to HTML at build time, and data such
  as the latest release is read then. No server routes, adapters or on-request rendering.
- Write sections as `.astro` components. Ship JavaScript only where the browser is needed: an
  interactive piece is a small Svelte 5 component hydrated with a `client:*` directive (the
  dictation demo, the download buttons and the crew today). Svelte components without one render as
  plain HTML, as the buttons do. Props passed to an island must be serializable.
- Read browser APIs (`navigator`, `matchMedia`) only in the browser: in `onMount`, or with
  `MediaQuery` from `svelte/reactivity`, so the static HTML stays valid without them.
- Environment variables are declared in the `env.schema` of `astro.config.ts` and read from
  `astro:env/server`, never from `process.env`.
- `compressHTML` is `true`, which keeps HTML's whitespace rules: a line break between a word
  and a tag is a space. Don't switch back to the JSX default, which drops it.
- Style with scoped `<style>` blocks and the shared tokens. Fonts are bundled through the
  `@fontsource` packages imported in `theme.css`, so the site never calls a font service.
  `Page.astro` preloads the ones in `fonts.ts`: without that, the text shows in a system font
  for a moment and then jumps. A new font for the top of the page goes there too.
- `public/_headers` lets browsers keep everything in `/_astro/` for good, since those names carry
  a hash. Never put a file there under a name that stays the same when its content changes.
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

Run every check with `pnpm verify` and make sure it passes with zero warnings. It runs
`pnpm verify:interface` (formatting, lint, types, tests and the build of every JS project) and
`pnpm verify:rust` (rustfmt, clippy with warnings denied and the Rust tests, against the locked
versions); run one of them alone while you work on that side.

Then:

- For anything visible, run the app with `pnpm dev:desktop` and confirm the change works,
  including error states, in both the widget and the settings window when relevant. For the
  website, check it with `pnpm dev:site` at desktop and phone widths.
- Apply _One design system_ above: update the site, the README and its screenshots when the
  change shows there.
- Update [README.md](README.md) when behavior, setup or commands change.
- Report honestly what was verified and what was not (for example macOS and Linux, which may
  not be testable locally).
