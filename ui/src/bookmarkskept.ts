// What the factory kept of each bookmarked page (card 967, `bookmarks.ts`): read once a card asks, and read again as
// the factory says it kept one (`bookmark.kept`, `bookmark.picture.kept`) or fetching is turned (`system.icons`).

import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import { call } from './api.ts';
import { stream } from './events.ts';

/** What the factory kept of a bookmarked page: nothing yet, or nothing to keep, is `kept` false. */
export interface Kept {
  kept: boolean;
  title?: string | null;
  summary?: string | null;
  site?: string | null;
  picture?: boolean;
  /** The day the article was written, where its page says one (`2026-12-05`). */
  published?: string | null;
  /** Whether the page lets itself be shown in a frame here, as it answered when it was fetched. */
  framed?: boolean;
}

const read_ = new Map<string, Signal<Kept | null>>();
let following = false;

/** Reads a bookmarked page's again: told it was kept, or the setting turned. */
function again(url: string | null): void {
  for (const [one, kept] of read_) if (url === null || one === url) void fetchInto(one, kept);
}

function fetchInto(url: string, into: Signal<Kept | null>): Promise<void> {
  return call<Kept>('GET', `/bookmarks?url=${encodeURIComponent(url)}`)
    .then((kept) => {
      into.value = kept;
    })
    .catch(() => {
      into.value = { kept: false };
    });
}

/** What the factory kept of the page at `url`, read once and followed: `null` while it is being read. */
export function keptOf(url: string): Signal<Kept | null> {
  if (!following) {
    following = true;
    stream.on(['bookmark.kept', 'bookmark.picture.kept'], (event) => again(typeof event.data?.url === 'string' ? event.data.url : ''));
    stream.on('system.icons', () => again(null));
  }
  let kept = read_.get(url);
  if (!kept) {
    kept = signal<Kept | null>(null);
    read_.set(url, kept);
    void fetchInto(url, kept);
  }
  return kept;
}
