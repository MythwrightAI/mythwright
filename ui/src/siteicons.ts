// Whether the factory fetches the small icons of the sites pages link to (card 963): a setting of the factory, off
// for a new one, turned in Settings by whoever manages it. A page draws a site's icon before each link to it while it
// is on, read from the factory (`/api/icons/<site>`), which fetched it once as the link was written; never from the
// site, which a page viewed asks nothing of. Read once and followed as it is turned (`system.icons`).

import { signal } from '@preact/signals';
import { call } from './api.ts';
import { stream } from './events.ts';

import { siteOf } from './siteof.ts';

export { siteOf };

export const iconsFetched = signal(false);

let reading: Promise<void> | null = null;
/** Reads whether icons are fetched, once a page asks, and follows it being turned from then on. */
export function readIcons(): Promise<void> {
  if (reading) return reading;
  stream.on('system.icons', (event) => {
    iconsFetched.value = event.data?.on === true;
  });
  reading = call<{ fetching: boolean }>('GET', '/icons')
    .then((read) => {
      iconsFetched.value = read.fetching;
    })
    .catch(() => {
      reading = null;
    });
  return reading;
}

/** Turns fetching icons on or off, as whoever manages the factory. */
export async function turnIcons(on: boolean): Promise<void> {
  const read = await call<{ fetching: boolean }>('PUT', '/icons/fetching', { on });
  iconsFetched.value = read.fetching;
}

/** Sites whose icon the factory has none of, as this page found: asked once a page and not again. */
export const without = new Set<string>();

/** How many times a site was taken out of `without` again: drawn as a new picture each time, the one that failed gone. */
export const iconsAgain = signal(0);

/** A site whose icon the factory may have now, as a page chose a bookmark of it (card 1217): asked again once. */
export function iconAgain(site: string | null): void {
  if (site && without.delete(site)) iconsAgain.value += 1;
}

/** Opens an outside address in a new tab, which the desktop window hands to the system's browser. */
export function openOutside(href: string): boolean {
  if (!siteOf(href) && !/^mailto:/i.test(href)) return false;
  window.open(href, '_blank', 'noopener');
  return true;
}
