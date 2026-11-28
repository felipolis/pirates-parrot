// The site's icon: the app's default parrot, drawn by the same component the
// app uses and written to `favicon.svg` at build time.
import Parrot from '@pirates-parrot/ui/Parrot.svelte';
import { DEFAULT_SKIN } from '@pirates-parrot/ui/skins';
import { render } from 'svelte/server';

export function GET(): Response {
  const { body } = render(Parrot, { props: { skin: DEFAULT_SKIN, size: 64 } });
  return new Response(body, { headers: { 'Content-Type': 'image/svg+xml' } });
}
