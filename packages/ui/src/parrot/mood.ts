/** What the parrot is up to, which picks its pose and how it moves. */
export type Mood =
  /** Waiting for the user: breathes and blinks. */
  | 'idle'
  /** Recording: sways and opens its beak with the user's voice. */
  | 'listening'
  /** Transcribing the last words. */
  | 'thinking'
  /** The text was delivered: hops with both wings up. */
  | 'happy'
  /** Something went wrong. */
  | 'sorry'
  /** The speech model is not available yet. */
  | 'sleeping'
  /** Says hello with a wink. */
  | 'waving';
