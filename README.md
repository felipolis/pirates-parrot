<p align="center">
  <img src="apps/desktop/src-tauri/icons/128x128@2x.png" width="128" alt="The app icon: Captain Scarlet, a red parrot in a pirate hat" />
</p>

<h1 align="center">Pirate's Parrot</h1>

<p align="center">
  Talk to your terminal. A parrot writes it down.
</p>

<p align="center">
  <img src="docs/media/hero.webp" width="860" alt="A terminal by a sunny bay with a dictated prompt, and a cheering parrot whose speech bubble says Pasted!" />
</p>

Pirate's Parrot is a small desktop widget that turns your voice into text **in real time,
entirely on your computer**. Press a shortcut (or click the parrot), say what you want, and the
words appear as you speak. When you stop, the text is pasted into whatever you were typing in:
a terminal running Claude Code or Codex, a chat box, an editor.

- **Live transcription that corrects itself.** Words show up while you talk, and the parrot goes
  back to fix one when the rest of the sentence makes it clear.
- **Forgives thinking out loud.** Say "I want the, I want the, I want the button" and it writes
  "I want the button". "Very, very good" stays as you said it.
- **Private by design.** Audio never leaves your machine. No account, no cloud, no database.
- **Stays out of the way.** A parrot in the corner of your screen that never steals focus.
- **Multilingual.** English, Portuguese, Spanish, French, German, Japanese and more, with
  automatic language detection, punctuation and capitalization. English terms in the middle of
  another language, like _commit_ or _pull request_, come out right.
- **Gives the space back.** One button removes the speech model from your computer.
- **Pick your crewmate.** Captain Scarlet, Blue Jack, Cabin Boy, Old Salt and Phantom Polly.
- **Keeps itself current.** It tells you when a new version is out and installs it when you say so.

## Download

Grab the installer for your system from the [latest release](../../releases/latest). Its notes
start with a table that says which file is yours:

| System                | File                                                    |
| --------------------- | ------------------------------------------------------- |
| Windows               | `…_x64-setup.exe` (or the `.msi`)                       |
| macOS (Apple silicon) | `…_aarch64.dmg`                                         |
| macOS (Intel)         | `…_x64.dmg`                                             |
| Linux                 | `.deb` (Debian, Ubuntu), `.rpm` (Fedora) or `.AppImage` |

Pirate's Parrot is not code-signed yet, so your system will warn you the first time:

- **Windows:** on "Windows protected your PC", click **More info**, then **Run anyway**.
- **macOS:** version 11 or later. After the first attempt to open it, go to System Settings →
  Privacy & Security and click **Open Anyway**. If macOS says the app is damaged, run
  `xattr -dr com.apple.quarantine "/Applications/Pirate’s Parrot.app"` in the Terminal.
- **Linux:** make the AppImage executable with `chmod +x`, or install the package with your
  package manager (for example `sudo apt install ./<downloaded-file>.deb`).

On first launch the settings window opens so you can download the speech model (2.35 GB on
computers with a capable graphics card, 529 MB on the others). After that the app works offline.

### Uninstalling

Uninstall the app as usual for your system. The speech model, your settings and the logs stay
behind in case you reinstall or update.

To remove them too on Windows, tick **Delete the application data** in the uninstaller of the
`.exe` installer. Otherwise, and on macOS and Linux, delete these folders:

| System  | Settings                                                | Speech model and logs                                                       |
| ------- | ------------------------------------------------------- | --------------------------------------------------------------------------- |
| Windows | `%APPDATA%\io.github.piratesparrot`                     | `%LOCALAPPDATA%\io.github.piratesparrot`                                    |
| macOS   | `~/Library/Application Support/io.github.piratesparrot` | The same folder, plus `~/Library/Logs/io.github.piratesparrot` for the logs |
| Linux   | `~/.config/io.github.piratesparrot`                     | `~/.local/share/io.github.piratesparrot`                                    |

## How it works

Speech recognition runs on
[Cohere Transcribe 2](https://huggingface.co/CohereLabs/cohere-transcribe-2.0), executed by
[transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) on your graphics card or
processor. The app looks at the computer and picks the most accurate of its two sizes that keeps
up with live speech:

| Model                    | Download | Used on                                                      |
| ------------------------ | -------- | ------------------------------------------------------------ |
| Cohere Transcribe 2      | 2.35 GB  | Graphics cards with 4 GB of memory or more, Apple silicon    |
| Cohere Transcribe 2 Nano | 529 MB   | Everything else: integrated graphics, or the processor alone |

While you talk, the parrot listens to the current stretch of speech again and again, a few times
per second. That is how later words correct earlier ones, and why the text is ready the moment you
stop. The newest words are dimmed until a second pass agrees with them.
[Silero VAD](https://github.com/snakers4/silero-vad) tells speech from silence, so pauses cost
nothing, and a small set of rules drops the words people repeat while they think.

The model is downloaded once, from the settings window, from a fixed revision on Hugging Face, and
verified against a pinned SHA-256 checksum. To free the disk, use _Remove from this computer_ in the
_Speech model_ page of the settings; the parrot downloads it again when you ask.

Besides that download, the only thing the app asks the internet is whether a new version is out
(see [Updates](#updates)). What you say, and the text it becomes, never leave your computer.

## Using it

1. Launch Pirate's Parrot. On first run a short guide downloads the speech model with you and
   has you try a first dictation.
2. Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Space</kbd> (<kbd>⌘</kbd>+<kbd>⇧</kbd>+<kbd>Space</kbd>
   on macOS) or click the parrot, and start talking.
3. Press the shortcut again or click the parrot to finish. The text is pasted where your cursor
   is and also copied to the clipboard.

Drag the parrot anywhere; it remembers the spot. Right-click it, or use the tray icon, to hide it
or open the settings, where you can change the language, microphone, shortcut
(toggle or hold-to-talk), what happens to the text and your parrot. A hidden parrot still pops
up while it listens to you, then goes away again.

> **Tip:** leave the language on automatic to switch languages between dictations. Pick a fixed one
> only if detection guesses wrong for you.

<table>
  <tr>
    <td><img src="docs/media/settings-model.webp" alt="The speech model page of the settings: the model, the graphics card it runs on and the button to remove it." /></td>
    <td><img src="docs/media/settings-crew.webp" alt="The crew page of the settings: the five parrots to choose from." /></td>
  </tr>
</table>

### Updates

A few times a day Pirate's Parrot asks GitHub whether a new version is out. When one is, the
parrot's right-click menu, the tray menu and the _About_ page of the settings offer to install it;
nothing is installed until you click. Updates are signed, and the app refuses any that are not
signed with the project's key. To stop the checks, choose _Only when I ask_ in the _About_ page
and use _Check now_ whenever you like.

## Development

Contributions are welcome. Read [AGENTS.md](AGENTS.md) first: it holds the project's quality bar
and conventions, for people and AI coding agents alike.

### Prerequisites

- [Rust](https://rustup.rs) (stable, 1.90 or newer)
- [Node.js](https://nodejs.org) 24 and [pnpm](https://pnpm.io)
- The [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your platform. On Linux
  also `libasound2-dev` (microphone) and `libxdo-dev` (pasting).
- [CMake](https://cmake.org) and, on Windows and Linux, the
  [Vulkan SDK](https://vulkan.lunarg.com/sdk/home), to compile the speech engine

### Commands

```sh
pnpm install            # install the JavaScript dependencies of every project
pnpm dev:desktop        # run the app in development mode
pnpm dev:site           # run the website at http://localhost:4321
pnpm build:desktop      # build unsigned installers into target/release/bundle
pnpm build:site         # build the website into apps/site/dist

pnpm verify             # every check: the two below
pnpm verify:interface   # formatting, lint, types, tests and the build of every JS project
pnpm verify:rust        # rustfmt, clippy and the Rust tests, against the locked versions

pnpm clean:all          # free the disk: delete everything generated or downloaded
```

You don't need to build an installer to try your changes. Keep `pnpm dev:desktop` running while
you work: changes to the interface (`apps/desktop/src/`) show up instantly, and changes to the
Rust code rebuild and restart the app on their own. The first run takes a few minutes to compile
everything; later rebuilds take seconds. `pnpm build:desktop` skips signing the update bundles,
which only the release workflow can do; its installers are for trying out a build, not for
publishing. Other Tauri commands run through `pnpm tauri …`.

Building fills the disk: Rust's `target` folder alone can pass 40 GB. `pnpm clean:all` deletes
the builds, the installed dependencies, the speech models, the app's cache and logs, and the caches
of Tauri and the speech engine (shared with your other projects, which fill them again when needed). It keeps the app's
settings and any `.env` file. An installed Pirate's Parrot uses the same models, so it will ask
to download them again too. Close the app first, and run `pnpm install` before working on the
project again.

To try the speech engine without the app, transcribe a WAV file with an installed model:

```sh
cargo run --release -p parrot-core --example transcribe_wav -- <model-dir> <audio.wav> [pt]
```

### Project layout

```
apps/
  desktop/            The desktop app
    src/              Svelte interface
      lib/api/        Typed bindings to the backend commands and events
      widget/         The floating parrot and its speech bubble
      settings/       The settings window
    src-tauri/        Desktop shell: windows, tray, global shortcut, clipboard and
                      the commands/events the interface uses
  site/               The presentation website (Astro), deployed to Cloudflare
packages/
  ui/                 The design system the app and the website share: colors, fonts,
                      the animated mascot and its skins, buttons, keys and icons
  releases/           What each release file is and who it is for, read by the
                      website and by the release workflow
crates/parrot-core/   Speech engine: microphone capture, live recognition,
                      model download and installation. No UI code.
tools/
  clean.ts            Deletes everything generated or downloaded, for `pnpm clean:all`
  release/            Script the release workflow runs to write the download guide
docs/media/           Screenshots used in this README
```

The backend owns all state. The frontend renders it from a snapshot plus events
(`engine-status`, `dictation-phase`, `transcript`, `level`, `dictation-result`,
`settings-changed`, `shortcut-problem`, `update-available`), and changes it only through
commands. Settings and
the widget's position live in small JSON files in the OS config folder; models in the OS local
data folder.

### Adding a parrot

A parrot is one picture, a sheet with its eight poses, in
[`packages/ui/src/parrot/art/`](packages/ui/src/parrot/art). The sheet is a transparent WebP of
2400 × 1200 pixels, four square poses per row, with the feet at the same spot in all of them:

| At rest | Eyes closed | Talking | Thinking |
| ------- | ----------- | ------- | -------- |
| Happy   | Sorry       | Asleep  | Waving   |

The first three must differ only in the face, since the app switches between them to blink and
talk. Then add an entry to [`skins.ts`](packages/ui/src/parrot/skins.ts) with a name, a tagline
and a backdrop color. It shows up in the settings, and on the website the next time it is built.

### The website

The presentation website in [`apps/site/`](apps/site) is an Astro site built into static files
and served by Cloudflare Workers. It draws the app's real parrots with the same Svelte component
the app uses, from [`packages/ui`](packages/ui). Most of the page is plain HTML; only the
dictation demo, the download buttons and the crew run in the browser. Its _One small, happy
window_ section shows
screenshots of the settings in `apps/site/src/assets/inside/`; retake them when the settings
change.

```sh
cp apps/site/.env.example apps/site/.env.local   # set GITHUB_REPOSITORY to owner/name
pnpm dev:site                                    # run it at http://localhost:4321
pnpm build:site                                  # build it into apps/site/dist
```

The download buttons read the latest GitHub release while the site builds.
[`site.yml`](.github/workflows/site.yml) checks the site on every pull request that touches
it, and deploys it when `main` changes and whenever a release is published. Deploying needs
two repository secrets: `CLOUDFLARE_API_TOKEN` (a token with the _Edit Cloudflare Workers_
permission) and `CLOUDFLARE_ACCOUNT_ID`.

### Commits and releases

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), because
releases are computed from them:

| Commit                          | Effect on the next version                       |
| ------------------------------- | ------------------------------------------------ |
| `fix: …`                        | Patch release (0.1.0 → 0.1.1)                    |
| `feat: …`                       | Minor release (0.1.0 → 0.2.0)                    |
| `feat!: …` or `BREAKING CHANGE` | Minor before 1.0 (0.1.0 → 0.2.0), major after it |
| `docs:`, `ci:`, `refactor:`, …  | No release on its own                            |

Releases are automated by [release-please](https://github.com/googleapis/release-please) in
[`release.yml`](.github/workflows/release.yml):

1. After every push to `main`, release-please opens or updates a release pull request. It bumps
   the version in `package.json`, `Cargo.toml` and `Cargo.lock` and adds the changes to
   [`CHANGELOG.md`](CHANGELOG.md).
2. Merge it when you want to ship. The workflow then builds the installers for Windows, macOS
   (Apple silicon and Intel) and Linux and attaches them with the signed update bundles. It
   checks that the update manifest (`latest.json`) covers every platform, writes a "Which file
   do I download?" table at the top of the notes, publishes the release, and redeploys the
   website so its download buttons offer the new version.

Never edit the version numbers or create release tags by hand. The repository needs _Settings →
Actions → General → Allow GitHub Actions to create and approve pull requests_ turned on for
release-please to open its pull request.

Update bundles are signed so installed copies can trust them. The key pair was created once
with `pnpm tauri signer generate --ci -p "" -w ~/.tauri/pirates-parrot.key`; its public half is
`plugins.updater.pubkey` in [`tauri.conf.json`](apps/desktop/src-tauri/tauri.conf.json), and
the contents of the private key file are the repository secret `TAURI_SIGNING_PRIVATE_KEY`. A
key protected by a password also needs `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Keep a backup of
the private key: without it, installed copies can no longer update themselves. The optional
repository variable `SITE_URL` adds a link to the website in the download guide.

## Troubleshooting

- **Windows blocks the build or the app.** Smart App Control refuses unsigned executables,
  including Rust build scripts. Development requires turning it off; release builds need code
  signing to run on machines that have it on.
- **macOS: text is copied but not pasted.** Grant Pirate's Parrot the Accessibility permission in
  System Settings → Privacy & Security, which macOS requires to send the paste keystroke.
- **Linux on Wayland:** global shortcuts and simulated paste depend on the compositor. Copy mode
  works everywhere.

## Credits and licenses

Pirate's Parrot is released under the [MIT license](LICENSE).

- Speech models: Cohere Transcribe 2 (Apache-2.0) and Silero VAD (MIT), as
  [converted](https://huggingface.co/handy-computer) for transcribe.cpp. They are downloaded at
  runtime and are not redistributed here.
- Inference: [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) (MIT).
- App shell: [Tauri](https://tauri.app) and [Svelte](https://svelte.dev).
