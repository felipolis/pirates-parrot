// Mirrors of the Rust types exchanged with the backend. Keep in sync with
// `src-tauri/src` (settings.rs, engine.rs, events.rs, commands.rs) and
// `crates/parrot-core/src`.

/** Language code such as `pt`, or `auto`. */
export type LanguageCode = string;

export type ShortcutMode = 'toggle' | 'hold';

export type OutputMode = 'copy' | 'copyAndPaste';

export interface Settings {
  /** Tauri accelerator, e.g. `CommandOrControl+Shift+Space`. */
  shortcut: string;
  shortcutMode: ShortcutMode;
  language: LanguageCode;
  /** Microphone identifier, or `null` for the system default. */
  microphone: string | null;
  output: OutputMode;
  /** Parrot skin identifier. */
  parrot: string;
  /** Whether to look for a newer version on GitHub a few times a day. */
  checkForUpdates: boolean;
}

/** The model picked for this computer. */
export interface ModelInfo {
  name: string;
  downloadBytes: number;
  /** Name of the graphics card or processor the model runs on. */
  processor: string;
}

/** How much of the model has been downloaded, in bytes. */
export interface DownloadProgress {
  downloaded: number;
  total: number;
}

export type EngineStatus =
  | { state: 'notInstalled'; model: ModelInfo }
  | { state: 'installing'; progress: DownloadProgress }
  | { state: 'loading' }
  | { state: 'ready'; model: ModelInfo }
  | { state: 'installFailed'; message: string }
  | { state: 'loadFailed' };

export type DictationPhase = 'idle' | 'listening' | 'finishing';

/** A dictation as it reads while the user talks. */
export interface LiveTranscript {
  /** Words that rarely change anymore. */
  confirmed: string;
  /** The newest words, still likely to change. */
  tentative: string;
}

export type DictationResult =
  | { kind: 'delivered'; text: string; pasted: boolean }
  | { kind: 'empty' }
  | { kind: 'failed'; message: string };

export interface Snapshot {
  settings: Settings;
  engine: EngineStatus;
  phase: DictationPhase;
  shortcutProblem: string | null;
  /** The newer version found so far, if any. */
  update: AvailableUpdate | null;
  /** The version of the running app. */
  version: string;
}

/** A newer version of the app, ready to install. */
export interface AvailableUpdate {
  version: string;
}

export interface LanguageOption {
  code: LanguageCode;
  name: string;
}

export interface InputDevice {
  id: string;
  name: string;
  isDefault: boolean;
}

export type Corner = 'topLeft' | 'topRight' | 'bottomLeft' | 'bottomRight';

export interface WidgetLayout {
  /** Corner holding the parrot while expanded; `null` when compact. */
  corner: Corner | null;
}
