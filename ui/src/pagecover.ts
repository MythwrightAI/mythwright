// A page's cover: the wide picture across the top of a topic's page, above
// its icon and title, as Notion has one. What its fields say it is, the
// gallery it may be chosen from, and how a drag moves its picture in its
// band. Nothing of the page is in it, so that its tests can read it;
// `views/topiccover.tsx` draws it.
//
// The topic's `cover` field holds one of three kinds, as the daemon reads
// them (`kernel::topics::cover`, whose cases these follow):
//
//   attachment:ratt_1a2b       a picture attached to the topic, read as the topic is
//   library:guides/map.png     a picture of its project's library, read as the library is
//   gradient:dusk              one of the gallery's, drawn from the theme's colours
//   colour:blue
//
// and `cover_position` how far down the picture its band shows, from 0 (its
// top) to 100 (its foot), the middle where it says nothing. Nothing written
// there is an address to fetch: anything else is drawn as no cover at all.

import { KIND_COLOURS } from './kinds.ts';

/** The gallery's gradients, by name, in the order they are offered (`kernel::topics::cover::GRADIENTS`). */
export const GRADIENTS = ['dusk', 'dawn', 'sea', 'forest', 'ember', 'orchid', 'slate', 'meadow'] as const;
export type Gradient = (typeof GRADIENTS)[number];

/** The gallery's plain colours: the theme's, as an icon's and a board's kinds are drawn in. */
export const COVER_COLOURS = KIND_COLOURS;
export type CoverColour = (typeof KIND_COLOURS)[number];

/** What a page's cover is. */
export type Cover =
  | { kind: 'attachment'; id: string }
  | { kind: 'library'; path: string }
  | { kind: 'gradient'; name: Gradient }
  | { kind: 'colour'; name: CoverColour };

/** Where the band stands on a picture that says nothing. */
export const MIDDLE = 50;

/** The endings of a library's file that is a picture a cover may be. */
const PICTURES = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'svg'];
const MOST_PATH = 512;

/** Whether `path`, from the top of a project, names a picture a cover may be. */
export function isCoverPath(path: string): boolean {
  const parts = path.split('/');
  const ending = path.includes('.') ? path.slice(path.lastIndexOf('.') + 1).toLowerCase() : '';
  return (
    [...path].length <= MOST_PATH &&
    parts.every((part) => part !== '' && part !== '.' && part !== '..') &&
    !/[\\\u0000-\u001f\u007f]/.test(path) &&
    PICTURES.includes(ending)
  );
}

/** What a page's `cover` field says it is: nothing for none, and for anything that is none of the kinds. */
export function coverOf(said: string | null | undefined): Cover | null {
  const kept = said ?? '';
  const at = kept.indexOf(':');
  if (at < 0) return null;
  const kind = kept.slice(0, at);
  const what = kept.slice(at + 1);
  if (kind === 'attachment') return /^ratt_[A-Za-z0-9_]+$/.test(what) ? { kind, id: what } : null;
  if (kind === 'library') return isCoverPath(what) ? { kind, path: what } : null;
  if (kind === 'gradient') return (GRADIENTS as readonly string[]).includes(what) ? { kind, name: what as Gradient } : null;
  if (kind === 'colour') return (COVER_COLOURS as readonly string[]).includes(what) ? { kind, name: what as CoverColour } : null;
  return null;
}

/** A cover as the field keeps it. */
export function coverWritten(cover: Cover): string {
  switch (cover.kind) {
    case 'attachment':
      return `attachment:${cover.id}`;
    case 'library':
      return `library:${cover.path}`;
    default:
      return `${cover.kind}:${cover.name}`;
  }
}

/** Whether a cover is a picture, which has a place to stand in its band: one of the gallery's is the same wherever it is. */
export const isPicture = (cover: Cover | null): cover is Extract<Cover, { kind: 'attachment' | 'library' }> => cover?.kind === 'attachment' || cover?.kind === 'library';

/** Where the band stands on a picture, as the field says it: the middle where it says nothing, held to 0–100. */
export function positionOf(said: number | null | undefined): number {
  if (typeof said !== 'number' || !Number.isFinite(said)) return MIDDLE;
  return Math.min(100, Math.max(0, said));
}

/**
 * Where the band stands after the picture is dragged `by` pixels down,
 * from where it stood (`from`, 0–100): a picture drawn `over` pixels
 * taller than its band (`object-fit: cover`) shows its top at 0 and its
 * foot at 100, so dragging it down shows more of its top. One no taller
 * than its band has nowhere to go. Kept to a tenth.
 */
export function dragged(from: number, by: number, over: number): number {
  if (!(over > 0)) return positionOf(from);
  const at = positionOf(from) - (by / over) * 100;
  return Math.round(Math.min(100, Math.max(0, at)) * 10) / 10;
}

/**
 * How much taller a picture of `natural` size is drawn than a band of
 * `band` size, fitted as `object-fit: cover` fits it: as wide as the band
 * or as tall, whichever covers it.
 */
export function overOf(natural: { width: number; height: number }, band: { width: number; height: number }): number {
  if (!(natural.width > 0 && natural.height > 0 && band.width > 0 && band.height > 0)) return 0;
  const scale = Math.max(band.width / natural.width, band.height / natural.height);
  return Math.max(0, natural.height * scale - band.height);
}

/** What a gallery cover is called where it is offered. */
export function coverCalled(cover: Cover): string {
  switch (cover.kind) {
    case 'gradient':
    case 'colour':
      return cover.name.charAt(0).toUpperCase() + cover.name.slice(1);
    case 'library':
      return cover.path.split('/').pop() ?? cover.path;
    default:
      return 'A picture of the page';
  }
}

/** Of a project's files and its libraries' folders, the pictures a cover may be taken from, by path, in the order they come. */
export function libraryPictures(paths: readonly string[], folders: readonly string[]): string[] {
  const within = (path: string) => folders.some((folder) => folder === '' || path.startsWith(`${folder.replace(/\/+$/, '')}/`));
  return paths.filter((path) => within(path) && isCoverPath(path));
}
