// What a tab pinned to a channel's Tools panel shows, and the panel's tabs
// in the order they stand: its own (Media, Channel, Board, Docs, the
// reader's choice of them), then those the channel pinned for everybody in
// it, then those the reader pinned there for themselves.
//
// A message the channel pins (card 707) is a pin of the same list, of the
// kind `message`: it is no tab of its own, and the panel gathers every one
// into one tab, its Pinned, which the channel's head lists too.
//
// A pin says what it shows as a tab of the workbench says it (`tab.ts`),
// with a view of a table or a board beside it, and is known by the same
// line the daemon knows it by (`kernel::pinned`, held to it case for case
// by `pinnedcases.json`). A tab the reader pinned is kept with their
// account (`people::arranged`: `tabs`), and so is a channel's they hid
// (`unseen`); the channel's own are the channel's (`talk::pins`), handed
// to each reader only where they may read what each shows. Nothing of the
// page is here.

import type { Message } from './api.ts';
import type { Arrangement } from './arranged.ts';
import type { Tab } from './tab.ts';
import { tabKey } from './tab.ts';

/** What a pinned tab shows: a tab of the workbench, and of a table or a board the view it shows. */
export type Pinned = Tab & { view?: string };

/** A tab of a channel's Tools panel kept with an account: the channel, and what it shows. */
export interface PinTab {
  channel: string;
  tab: Pinned;
}

/** A tab a channel pinned for everybody in it, as the daemon hands it; a pinned message with the message as it reads now. */
export interface PublicPin {
  key: string;
  tab: Pinned;
  by: string;
  by_name: string;
  added: number;
  message?: Message;
}

/** Each kind a pinned tab may show: the words that name one, in the order its key says them, and those it may say beside them. */
export const KINDS: [string, string[], string[]][] = [
  ['activity', [], []],
  ['metrics', [], []],
  ['api', [], []],
  ['project', ['id'], []],
  ['board', ['project'], ['view']],
  ['table', ['project', 'name'], ['view']],
  ['library', ['project', 'name'], ['view']],
  ['mockups', ['project', 'name'], ['view']],
  ['analytics', ['project', 'name'], []],
  ['file', ['project', 'path'], []],
  ['livepage', ['project', 'path'], []],
  ['repo', ['project'], []],
  ['git', ['project'], []],
  ['environments', ['project'], []],
  ['insights', ['project'], []],
  ['pipelines', ['project'], []],
  ['design', ['project'], []],
  ['blueprints', ['project'], []],
  ['run', ['id'], []],
  ['topic', ['id'], ['title', 'wiki']],
  // A message said in the channel, pinned there for everybody in it (card 707): never a tab of one's own.
  ['message', ['id'], []],
];

/** The most letters any word of a pinned tab has, as the daemon holds it. */
export const LONGEST = 512;

/** Whether a tab of the workbench is something a channel's Tools panel can have pinned. */
export function pinnable(tab: Tab): boolean {
  return (tab.kind as string) !== 'message' && KINDS.some(([kind]) => kind === tab.kind);
}

/** Whether a channel's pin is of a message said there, which is listed among its Pinned and is no tab. */
export const isMessagePin = (pin: PublicPin): boolean => (pin.tab.kind as string) === 'message';

/** The key the pin of the message `id` is known by. */
export const messageKey = (id: string): string => `message:${id}`;

/** What pins the message `id`: a pin's `tab`, of the kind no workbench tab is. */
export const messageTab = (id: string): Pinned => ({ kind: 'message', id }) as unknown as Pinned;

/** The pages that need the room of a tab, and open in one from the panel: a design's canvas, a repository's history. */
const WIDE = ['design', 'git'];

/** Whether what a pinned tab shows is drawn in the panel, or opens in a tab of its own. */
export function drawnInPanel(tab: Pinned): boolean {
  return !WIDE.includes(tab.kind);
}

/** The line a pinned tab is known by: its kind and the words that name it after a `:` each (as its tab's key), and a view after a `#`. */
export function pinKey(tab: Pinned): string {
  const of = KINDS.find(([kind]) => kind === tab.kind);
  const fields = tab as unknown as Record<string, string | undefined>;
  const key = of ? [tab.kind, ...of[1].map((field) => fields[field] ?? '')].join(':') : tabKey(tab);
  return tab.view ? `${key}#${tab.view}` : key;
}

/** What `said` shows, as the daemon keeps it, or the sentence the daemon refuses it in. */
export function pinChecked(said: unknown): Pinned | string {
  if (!said || typeof said !== 'object' || Array.isArray(said)) return 'A tab is said as a mapping of its `kind` and the words that name it.';
  const fields = said as Record<string, unknown>;
  const kind = fields.kind;
  if (typeof kind !== 'string') return 'A tab says its `kind`: the page it shows, as `activity` or `board`.';
  const of = KINDS.find(([one]) => one === kind);
  if (!of) return `\`${kind}\` is no page a pinned tab shows: it is one of ${KINDS.map(([one]) => one).join(', ')}.`;
  const [, named, may] = of;
  const kept: Record<string, string> = { kind };
  for (const [field, value] of Object.entries(fields)) {
    if (field === 'kind' || (value === null && may.includes(field))) continue;
    if (!named.includes(field) && !may.includes(field)) {
      const says = [...named, ...may].map((one) => `\`${one}\``);
      return says.length ? `\`${field}\` is nothing a tab of \`${kind}\` says: it says ${says.join(', ')}.` : `\`${field}\` is nothing a tab of \`${kind}\` says: it says its kind alone.`;
    }
    if (typeof value !== 'string' || !value.trim() || [...value].length > LONGEST || /\p{Cc}/u.test(value)) return `\`${field}\` of a tab is words on one line, ${LONGEST} letters at most.`;
    if (named.indexOf(field) >= 0 && named.indexOf(field) + 1 < named.length && value.includes(':')) return `\`${field}\` of a tab has no \`:\` in it.`;
    kept[field] = value;
  }
  const missing = named.find((field) => kept[field] === undefined);
  if (missing) return `A tab of \`${kind}\` says its \`${missing}\`.`;
  return kept as unknown as Pinned;
}

/** Only what names a tab and its view: what the workbench keeps beside it (a members' page at a tab, a topic's title) is no part of a pin but a topic's. */
export function pinOf(tab: Tab, view?: string | null): Pinned | null {
  if (!pinnable(tab)) return null;
  const [, named, may] = KINDS.find(([kind]) => kind === tab.kind)!;
  const fields = tab as unknown as Record<string, unknown>;
  const kept: Record<string, unknown> = { kind: tab.kind };
  for (const field of [...named, ...may]) if (typeof fields[field] === 'string' && fields[field] !== '') kept[field] = fields[field];
  if (view && may.includes('view')) kept.view = view;
  return kept as unknown as Pinned;
}

/** One tab of the panel, in the order they stand, each known by an id of its own among them. */
export type PanelTab =
  | { id: string; kind: 'own'; panel: string }
  | { id: string; kind: 'messages'; pins: PublicPin[] }
  | { id: string; kind: 'everyone'; pin: PublicPin }
  | { id: string; kind: 'mine'; tab: Pinned };

/** The id of the one tab that lists the messages a channel pins, its Pinned. */
export const PINNED_MESSAGES = 'pinned';

/** The id a channel's pin is known by among the panel's tabs, and one of the reader's. */
export const everyoneId = (key: string) => `everyone:${key}`;
export const mineId = (key: string) => `mine:${key}`;

/**
 * The panel's tabs beside `channel`, in the order they stand: its own, those the channel pinned that the reader did
 * not hide, then the reader's own there. One the reader pinned that the channel pins too is shown once, as the
 * channel's, unless they hid that one.
 */
export function panelTabs(own: string[], everyone: PublicPin[], arrangement: Pick<Arrangement, 'tabs' | 'unseen'>, channel: string): PanelTab[] {
  const hidden = new Set((arrangement.unseen ?? []).filter((one) => one.channel === channel).map((one) => pinKey(one.tab)));
  // The messages the channel pins are one tab, its Pinned, first of the channel's: there while it pins any, and hidden by nobody.
  const messages = everyone.filter(isMessagePin);
  const shared = everyone.filter((pin) => !isMessagePin(pin) && !hidden.has(pin.key));
  const there = new Set(shared.map((pin) => pin.key));
  const mine = (arrangement.tabs ?? []).filter((one) => one.channel === channel && !there.has(pinKey(one.tab)));
  return [
    ...own.map((panel): PanelTab => ({ id: panel, kind: 'own', panel })),
    ...(messages.length ? [{ id: PINNED_MESSAGES, kind: 'messages', pins: messages } as PanelTab] : []),
    ...shared.map((pin): PanelTab => ({ id: everyoneId(pin.key), kind: 'everyone', pin })),
    ...mine.map((one): PanelTab => ({ id: mineId(pinKey(one.tab)), kind: 'mine', tab: one.tab })),
  ];
}

/** The channel's pins the reader hid from themselves there, to be brought back. */
export function hiddenPins(everyone: PublicPin[], arrangement: Pick<Arrangement, 'unseen'>, channel: string): PublicPin[] {
  const hidden = new Set((arrangement.unseen ?? []).filter((one) => one.channel === channel).map((one) => pinKey(one.tab)));
  return everyone.filter((pin) => !isMessagePin(pin) && hidden.has(pin.key));
}

/** A list of tabs of channels with `tab` there in `channel` (at the end) or not. */
function toggled(list: PinTab[] | undefined, channel: string, tab: Pinned, there: boolean): PinTab[] {
  const key = pinKey(tab);
  const rest = (list ?? []).filter((one) => one.channel !== channel || pinKey(one.tab) !== key);
  return there ? [...rest, { channel, tab }] : rest;
}

/** Said only where there are any, as the daemon hands an arrangement. */
function part<K extends 'tabs' | 'unseen'>(name: K, list: PinTab[]): Partial<Record<K, PinTab[]>> {
  return list.length ? ({ [name]: list } as Partial<Record<K, PinTab[]>>) : {};
}

/** The same arrangement with `tab` pinned in `channel` for the reader, or unpinned. */
export function withMine(arrangement: Arrangement, channel: string, tab: Pinned, pinned: boolean): Arrangement {
  const { tabs: _, ...rest } = arrangement;
  return { ...rest, ...part('tabs', toggled(arrangement.tabs, channel, tab, pinned)) };
}

/** The same arrangement with the channel's pin of `tab` hidden from the reader there, or shown again. */
export function withUnseen(arrangement: Arrangement, channel: string, tab: Pinned, hidden: boolean): Arrangement {
  const { unseen: _, ...rest } = arrangement;
  return { ...rest, ...part('unseen', toggled(arrangement.unseen, channel, tab, hidden)) };
}

/** Something the + offers to add: the panel's own tab, a channel's pin brought back, or a page. */
export interface Offer {
  id: string;
  group: 'own' | 'hidden' | 'pages' | 'found';
  title: string;
  /** Where it is, said faintly: its project. */
  where?: string;
  /** Of the panel's own tabs, which. */
  panel?: string;
  /** Of a page, what it shows. */
  tab?: Pinned;
}

/** The offers whose name and place hold every word typed, whatever their capitals; all of them where nothing is. */
export function narrowed<T extends { title: string; where?: string }>(offers: T[], typed: string): T[] {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return offers;
  return offers.filter((offer) => {
    const said = `${offer.title} ${offer.where ?? ''}`.toLowerCase();
    return words.every((word) => said.includes(word));
  });
}

/** The pages a search found that a tab can show, each once and none already offered. */
export function foundPages(found: Pinned[], offered: Offer[]): Pinned[] {
  const seen = new Set(offered.flatMap((offer) => (offer.tab ? [pinKey(offer.tab)] : [])));
  return found.filter((tab) => {
    const key = pinKey(tab);
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}
