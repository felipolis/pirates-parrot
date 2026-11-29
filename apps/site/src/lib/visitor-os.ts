// The desktop system the visitor is browsing from, read in the browser.

export type OperatingSystem = 'windows' | 'macos' | 'linux';

/** Chromium's structured platform hint, not yet in TypeScript's DOM types. */
interface NavigatorWithUserAgentData extends Navigator {
  userAgentData?: { platform: string; mobile: boolean };
}

/** The visitor's desktop system, or `null` on phones and unknown systems. */
export function detectVisitorOs(): OperatingSystem | null {
  const { userAgentData, userAgent } = navigator as NavigatorWithUserAgentData;
  if (userAgentData?.mobile || /Android|iPhone|iPad/.test(userAgent)) return null;

  const platform = userAgentData?.platform ?? userAgent;
  if (/Win/i.test(platform)) return 'windows';
  // iPads present themselves as Macs; unlike Macs, they have a touch screen.
  if (/Mac/i.test(platform)) return navigator.maxTouchPoints > 1 ? null : 'macos';
  if (/Linux|X11/i.test(platform)) return 'linux';
  return null;
}
