// A project's links, as plain values: a channel or a page of the factory's
// wikis shown under a project without being the project's (`link:channel:<id>`,
// `link:page:<id>` in its outline, `outline.ts`). The channel stays in its own
// workspace and group, and the page in its wiki; a link only says that it is
// shown here too, by its own name, and opens it where it is.
//
// The daemon hands an outline with no link to anything its reader may not
// read. What is drawn of the rest is what the page has of channels and pages
// now (`drawnLinks`): one archived, in the Trash or not read yet is passed
// over and kept, and is drawn again as it comes back.
//
// Holds nothing of the page, so that its tests can read it.

import { isLink, LINK_CHANNEL, LINK_PAGE } from './outline.ts';
import type { Laid } from './outline.ts';

/** What a link links to, as the page has it: a channel or a page. */
export type Linked = { kind: 'channel'; id: string } | { kind: 'page'; id: string };

/** What the link `key` links to: nothing where it is no link. */
export function linkedBy(key: string): Linked | null {
  if (key.startsWith(LINK_CHANNEL) && key.length > LINK_CHANNEL.length) return { kind: 'channel', id: key.slice(LINK_CHANNEL.length) };
  if (key.startsWith(LINK_PAGE) && key.length > LINK_PAGE.length) return { kind: 'page', id: key.slice(LINK_PAGE.length) };
  return null;
}

/** The key of a link to `linked`. */
export const linkKey = (linked: Linked): string => (linked.kind === 'channel' ? LINK_CHANNEL : LINK_PAGE) + linked.id;

/** A channel as much as a link to it needs: whether it is archived, and whether it is a conversation, which is linked nowhere. */
export interface ChannelHad {
  id: string;
  name: string;
  title?: string | null;
  kept?: boolean;
  archived?: unknown;
  conversation?: boolean;
}

/** A page as much as a link to it needs: a library's (one with a `kind`: the library, a folder or a document of it) is its project's, and is linked nowhere. */
export interface PageHad {
  id: string;
  title: string;
  kind?: string;
  icon?: string | null;
}

/** Whether a channel can be linked and drawn: one of the channels, neither archived nor a conversation. */
export const channelLinkable = (channel: ChannelHad): boolean => !channel.archived && !channel.conversation;

/** Whether a page can be linked and drawn: a page of a wiki, not a library's. */
export const pageLinkable = (page: PageHad): boolean => page.kind === undefined || page.kind === null;

/** What a channel is called where it is linked: a private one by its title, an open one by its name after a `#`. */
export const channelCalled = (channel: ChannelHad): string => (channel.kept ? (channel.title ?? channel.name) : `#${channel.name}`);

/** One link as it is drawn: its key, what it links to, and what that is called. */
export interface LinkDrawn {
  key: string;
  linked: Linked;
  label: string;
  /** A private channel, which is drawn with a lock. */
  kept?: boolean;
  /** A page's icon, as it has one. */
  icon?: string | null;
}

/**
 * The links of `keys` (every thing an outline names) that are drawn, in
 * that order, from the channels and pages the page has now: one to a
 * channel or page it does not have, or has archived, is passed over.
 */
export function drawnLinks(keys: string[], channels: ChannelHad[], pages: PageHad[]): LinkDrawn[] {
  return keys.filter(isLink).flatMap((key): LinkDrawn[] => {
    const linked = linkedBy(key);
    if (!linked) return [];
    if (linked.kind === 'channel') {
      const channel = channels.find((one) => one.id === linked.id);
      return channel && channelLinkable(channel) ? [{ key, linked, label: channelCalled(channel), kept: !!channel.kept }] : [];
    }
    const page = pages.find((one) => one.id === linked.id);
    return page && pageLinkable(page) ? [{ key, linked, label: page.title || 'Untitled', icon: page.icon ?? null }] : [];
  });
}

/** What a link is, said faintly where it is told from what it links to: `Link · channel`, `Link · page`. */
export const linkIs = (linked: Linked): string => `Link · ${linked.kind}`;

/** One thing offered to be linked: what it is, what it is called, and the words it is found by. */
export interface Offer {
  linked: Linked;
  label: string;
  says: string[];
  kept?: boolean;
  icon?: string | null;
}

/** The channels that can be linked, each as it is offered, by what it is called. */
export function channelOffers(channels: ChannelHad[]): Offer[] {
  return channels
    .filter(channelLinkable)
    .map((channel) => ({ linked: { kind: 'channel' as const, id: channel.id }, label: channelCalled(channel), says: [channel.name, channel.title ?? ''], kept: !!channel.kept }))
    .sort((a, b) => a.label.replace(/^#/, '').localeCompare(b.label.replace(/^#/, '')));
}

/** The pages that can be linked, each as it is offered, by its title. */
export function pageOffers(pages: PageHad[]): Offer[] {
  return pages
    .filter(pageLinkable)
    .map((page) => ({ linked: { kind: 'page' as const, id: page.id }, label: page.title || 'Untitled', says: [page.title], icon: page.icon ?? null }))
    .sort((a, b) => a.label.localeCompare(b.label));
}

/** How many things the picker offers at once: the rest are found by typing. */
export const OFFERED = 12;

/**
 * What the picker offers for what was typed: those whose words hold every
 * word typed, whatever their capitals, those already linked left out,
 * those whose name begins with what was typed first, at most `OFFERED`.
 */
export function offered(offers: Offer[], typed: string, linked: string[]): Offer[] {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  const said = (offer: Offer) => [offer.label, ...offer.says].join(' ').toLowerCase();
  const found = offers.filter((offer) => !linked.includes(linkKey(offer.linked)) && words.every((word) => said(offer).includes(word)));
  const first = words.join(' ');
  const begins = (offer: Offer) => offer.label.toLowerCase().replace(/^#/, '').startsWith(first);
  return [...found.filter(begins), ...found.filter((offer) => !begins(offer))].slice(0, OFFERED);
}

/** Where `key` is drawn (`laidOut`): the folder it is in (nothing for the top) and what is drawn after it there; nothing where it is not drawn. What puts it back where it was. */
export function whereIs(laid: Laid[], key: string, into: string | null = null): { into: string | null; before: string | null } | null {
  for (const [at, one] of laid.entries()) {
    if (!('folder' in one) && one.thing === key) {
      const next = laid[at + 1];
      return { into, before: next ? ('folder' in next ? next.folder : next.thing) : null };
    }
    if ('folder' in one) {
      const found = whereIs(one.items, key, one.folder);
      if (found) return found;
    }
  }
  return null;
}
