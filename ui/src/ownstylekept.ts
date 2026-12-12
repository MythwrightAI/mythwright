// The factory's own stylesheet (`shaped::styled` in the daemon):
// `styles/custom.css` of its application project, which every page puts
// after the client's own styles, for everybody using the factory. Read once
// the stream of events is there and followed: saved, switched off or on
// (`part.style`), every open page takes it up at once, with no reload.
//
// The sheet is put at the end of the page's body, after every style the
// client has or adds to its head later (an editor's), so that what it says
// is said over them. What it names beside it, the daemon has already made
// addresses of its own (`kernel::sheet`), saying which page asks (`by`);
// what it names elsewhere the page's policy refuses
// (`served::client::CLIENT_POLICY`).
//
// `?nocss` in the address leaves it out of that one window, whatever is
// said after: the way back in when a sheet breaks the client. `mw part css
// off` leaves it out of every page.

import { effect, signal } from '@preact/signals';
import { call, pageKey, shown } from './api.ts';
import { gathered, OWN } from './gathered.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { leftOut, styledOf, wornVersion } from './ownstyle.ts';
import type { Styled } from './ownstyle.ts';
import { sentOnce } from './sent.ts';
import { me } from './store.ts';

export const ownStyle = {
  stands: () => gathered<Styled>('/parts/css', OWN),
  switch: (on: boolean) => call<Styled>('PUT', '/parts/css', { on }),
};

/** Whether this window was opened leaving it out. */
export const leftOutHere = typeof location !== 'undefined' && leftOut(location.search);

/** How the sheet stands, as the page last heard it. */
export const styled = signal<Styled | null>(null);

const held = () => me.value?.principal.scopes ?? [];
/** Whether whoever is signed in reads it: as they read the client's themes. */
export const readsStyle = () => covers(held(), 'themes:read');
/** Whether they may switch it, which managing the factory takes. */
export const switchesStyle = () => covers(held(), 'admin');

/** The element the sheet is in, where the page wears one. */
export const SHEET_ID = 'own-style';

let asked = 0;
/** Puts the sheet of `version` on the page, or takes it off for nothing; of two asked at once, the later is worn. */
async function wear(version: string | null): Promise<void> {
  const nth = ++asked;
  const had = document.getElementById(SHEET_ID);
  if (version === null) {
    had?.remove();
    return;
  }
  if (had?.dataset.version === version) return;
  let text: string | null = null;
  try {
    // Sent once more where the browser dropped it (`sent.ts`): dropped, nothing read it again until the next save.
    const answer = await sentOnce('GET', () => fetch(shown('/api/parts/style'), { headers: pageKey(), credentials: 'same-origin', cache: 'no-store' }));
    text = answer.status === 200 ? await answer.text() : '';
  } catch {
    return;
  }
  if (nth !== asked) return;
  const sheet = (document.getElementById(SHEET_ID) as HTMLStyleElement | null) ?? document.createElement('style');
  sheet.id = SHEET_ID;
  sheet.dataset.version = version;
  sheet.textContent = text;
  // Last on the page: put again where something was added after it.
  if (sheet.parentNode !== document.body || sheet.nextElementSibling) document.body.append(sheet);
}

if (typeof document !== 'undefined') effect(() => void wear(wornVersion(styled.value, leftOutHere)));

/** How many times `part.style` has been heard on this page. */
let heard = 0;

/** Reads how it stands. */
export async function readStyled(): Promise<void> {
  const who = me.value?.actor;
  if (!who || !readsStyle()) return;
  const before = heard;
  const read = await ownStyle.stands().catch(() => null);
  if (!read || me.value?.actor !== who) return;
  // A `part.style` heard while it was on its way may say what is after it, and stands: it is read again. Drawn over
  // it, a sheet saved as the page read how it stood was worn and then taken off at once, until the next save (eight
  // pages at once on two processors, the read answered two seconds late).
  if (heard !== before) return void readStyled();
  styled.value = styledOf(read);
}

/** Switches it on or off for everybody; what is then worn is what is heard. */
export async function switchStyle(on: boolean): Promise<void> {
  styled.value = styledOf(await ownStyle.switch(on)) ?? styled.value;
}

stream.on('part.style', (event) => {
  heard += 1;
  const said = styledOf(event.data);
  if (said && me.value) styled.value = said;
});
// Read once the stream is there, and again whenever it is back, since what was said meanwhile was not heard.
stream.onStatus((up) => {
  if (up && me.value) void readStyled();
});
// Nobody's once nobody is signed in.
effect(() => {
  if (!me.value) styled.value = null;
});
