// The crew of parrots the user can pick from. Each one is a sheet of poses in
// `art/`, all laid out alike (see `Parrot.svelte`), so adding a parrot is a
// matter of drawing its sheet and adding an entry here.

import blueJack from './art/blue-jack.webp?url';
import cabinBoy from './art/cabin-boy.webp?url';
import captainScarlet from './art/captain-scarlet.webp?url';
import oldSalt from './art/old-salt.webp?url';
import phantomPolly from './art/phantom-polly.webp?url';

export interface ParrotSkin {
  id: string;
  name: string;
  tagline: string;
  /** URL of the sheet of poses. */
  sheet: string;
  /** The scene that suits the parrot, as a CSS color for behind it. */
  backdrop: string;
  /** Hovers in the air instead of standing. */
  floats?: boolean;
}

const CAPTAIN_SCARLET: ParrotSkin = {
  id: 'captain-scarlet',
  name: 'Captain Scarlet',
  tagline: 'Has commanded more ships than she has lost.',
  sheet: captainScarlet,
  backdrop: '#8fe0d8',
};

export const SKINS: readonly ParrotSkin[] = [
  CAPTAIN_SCARLET,
  {
    id: 'blue-jack',
    name: 'Blue Jack',
    tagline: 'Never seen without his lucky bandana.',
    sheet: blueJack,
    backdrop: '#ffb3a7',
  },
  {
    id: 'cabin-boy',
    name: 'Cabin Boy',
    tagline: 'First voyage. Learns every word.',
    sheet: cabinBoy,
    backdrop: '#ffd976',
  },
  {
    id: 'old-salt',
    name: 'Old Salt',
    tagline: 'Has a story for every scar.',
    sheet: oldSalt,
    backdrop: '#9bd3f5',
  },
  {
    id: 'phantom-polly',
    name: 'Phantom Polly',
    tagline: 'Haunts the ship. Repeats everything you say.',
    sheet: phantomPolly,
    backdrop: '#aaa2ec',
    floats: true,
  },
];

/** The parrot new users start with. */
export const DEFAULT_SKIN = CAPTAIN_SCARLET;

/** The skin with `id`, or the default one if it no longer exists. */
export function skinById(id: string | undefined): ParrotSkin {
  return SKINS.find((skin) => skin.id === id) ?? DEFAULT_SKIN;
}
