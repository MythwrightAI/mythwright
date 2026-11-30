// What stands before a page's title wherever the page is named: its own
// icon, which is the topic's `icon` field, or the plain page's.
//
// The field holds an emoji, or the name of an icon of the client's set
// (`icons.ts`), as the daemon reads one (`kernel::topics::icon_said`,
// whose cases these follow): a name is small letters, digits and dashes;
// an emoji has no letter, digit or space of plain text in it. A name may
// say a colour of the theme's after a colon (`book-open:blue`, the
// colours a board's kinds are drawn in, `KIND_COLOURS`); without one an
// icon is drawn in the colour of the text, as the plain page's is, and an
// emoji is as it is (the owner, 2026-11-30). Anything
// else written there (by a row's form, say) is drawn as the plain page's,
// and nothing fails. Nothing here draws: `views/pageicon.tsx` does.

import { KIND_COLOURS } from './kinds.ts';
import type { TopicLine } from './topicpage.ts';

/** What a page's icon is: none of its own (the plain page's), an emoji, or an icon of the set by its name, in a colour of the theme's or the text's (`colour` nothing). */
export type PageIcon = { kind: 'page' } | { kind: 'emoji'; emoji: string } | { kind: 'icon'; name: string; colour: IconColour | null };

/** A colour an icon of the set may be drawn in, by name: each the tag colour of its place (`.tag-<n>`). */
export type IconColour = (typeof KIND_COLOURS)[number];

/** The colours offered for an icon, in the order they are offered, after the text's own. */
export const ICON_COLOURS: readonly IconColour[] = KIND_COLOURS;

/** The tag colour (`.tag-<n>`) an icon's colour is drawn in. */
export const tagOf = (colour: IconColour): number => ICON_COLOURS.indexOf(colour);

/** What the field keeps for an icon of the set in a colour, or in the text's where none. */
export const iconWritten = (name: string, colour: IconColour | null): string => (colour ? `${name}:${colour}` : name);

/** The most characters an emoji written as an icon holds, as the daemon counts them. */
const MOST_EMOJI = 16;
const MOST_NAME = 64;

/** Whether `said` is the name of an icon of the set, as it is written: `book-open`. */
export function isIconName(said: string): boolean {
  return said.length <= MOST_NAME && /^[a-z0-9]+(-[a-z0-9]+)*$/.test(said);
}

/** What a page's `icon` field says it is drawn with. */
export function pageIconOf(said: string | null | undefined): PageIcon {
  const icon = (said ?? '').trim();
  if (icon === '') return { kind: 'page' };
  const [name, colour, more] = icon.split(':');
  if (more === undefined && name !== undefined && isIconName(name)) {
    // A colour the client has no tag of is the text's, and nothing fails.
    const known = ICON_COLOURS.find((one) => one === colour) ?? null;
    if (colour === undefined || colour !== '') return { kind: 'icon', name, colour: known };
  }
  const letters = [...icon];
  if (letters.length <= MOST_EMOJI && !letters.some((one) => one.codePointAt(0)! < 128 || /\s/u.test(one))) return { kind: 'emoji', emoji: icon };
  return { kind: 'page' };
}

/** The icon of the page `id` among the pages read; the plain page's where it is not among them, or has none. */
export function iconOfPage(lines: TopicLine[], id: string): PageIcon {
  return pageIconOf(lines.find((line) => line.id === id)?.icon);
}
