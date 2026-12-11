// What the factory kept of each bookmarked page (card 967, `bookmarks.ts`), and of each mentioned or embedded one (card
// 1217): read once a card asks, and read again as the factory says it kept one or asked it and had nothing
// (`bookmark.kept`, `bookmark.picture.kept`, `bookmark.missing`), or fetching is turned (`system.icons`); and what is
// asked of it as a person chooses a bookmark, a mention or an embed (`askFor`).

import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import { call } from './api.ts';
import { stream } from './events.ts';
import { iconAgain, siteOf } from './siteicons.ts';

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
  /** Where nothing is kept, why: fetching off, the page never fetched, or asked once and nothing had. */
  why?: string;
}

/** What sandbox a page framed in the factory's page for it is held to: the same that page says (`kernel::sites::FRAMED_MAY`). */
export const FRAMED_MAY = 'allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox allow-forms';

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
    stream.on(['bookmark.kept', 'bookmark.picture.kept', 'bookmark.missing'], (event) => again(typeof event.data?.url === 'string' ? event.data.url : ''));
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

/**
 * Asks the factory to fetch the page at `url` once, chosen on the page `page` as a bookmark, a mention or an embed by
 * whoever may write it (`POST /api/bookmarks`): what it kept, which every card, chip and frame of it then reads too.
 */
export async function askFor(url: string, page: string): Promise<Kept> {
  const kept = await call<Kept>('POST', '/bookmarks', { url, page });
  // Its site's icon is fetched by then too: a card drawn before it, which found none, asks again.
  iconAgain(siteOf(url));
  const into = read_.get(url);
  if (into) into.value = kept;
  else read_.set(url, signal<Kept | null>(kept));
  return kept;
}
