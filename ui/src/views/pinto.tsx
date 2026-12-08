// Pin to a channel: what a tab's own menu and a page's gear offer, to pin
// what the page shows to a channel's Tools panel, for the reader alone or,
// where they manage the channel, for everybody in it. The channel the
// reader was last in is offered first, by name; every other they are in is
// found in Pin to another channel…'s picker (`pinpicker.tsx`, card 1107),
// once each, by name, with who it is for chosen on its line.

import type { Channel } from '../api.ts';
import { hashed } from '../kept.ts';
import { pinOf } from '../pinned.ts';
import type { Tab } from '../tab.ts';
import { channelsToPinTo, managesPins, pinTo } from '../toolspins.ts';
import { viewShown } from '../viewshown.ts';
import { askPinTo } from './pinpicker.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';

/** The view a table or a board shows the reader now, which a pin of it keeps. */
function viewNow(tab: Tab): string | null {
  if (tab.kind === 'board') return viewShown(tab.project, 'board');
  if (tab.kind === 'table' || tab.kind === 'library' || tab.kind === 'mockups') return viewShown(tab.project, tab.name);
  return null;
}

/** The lines that pin `tab` to a channel: none where it is nothing a tab of the panel shows, or the reader is in no channel. */
export function pinLines(tab: Tab): Offered[] {
  const pin = pinOf(tab, viewNow(tab));
  const project = 'project' in tab ? tab.project : undefined;
  const offered = channelsToPinTo(2, project);
  if (!pin || offered.length === 0) return [];
  const [first, ...rest] = offered as [Channel, ...Channel[]];
  const forAll = (channel: Channel, label: string): Offered[] => (managesPins(channel) ? [{ label, act: () => void pinTo(channel, pin, true, hashed(channel)) }] : []);
  const lines: Offered[] = [
    {
      label: `Pin to ${hashed(first)}`,
      mark: signs.pin(),
      apart: true,
      sub: [{ label: 'For me', act: () => void pinTo(first, pin, false, hashed(first)) }, ...forAll(first, `For everyone in ${hashed(first)}`)],
      act: () => undefined,
    },
  ];
  if (rest.length) lines.push({ label: 'Pin to another channel…', mark: signs.pin(), act: () => askPinTo(pin, project) });
  return lines;
}
