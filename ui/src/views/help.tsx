// What the ? at the top right of the window offered, which is System ›
// Version now (card 1116, `versionpanel.tsx`): what somebody would say in
// a report (the program and its version, the system, the browser), put on
// the clipboard for them to paste and sent nowhere. The program's own
// mark, which opens the page about it, is at the top of the rail (`app.tsx`).

import { api } from '../api.ts';
import type { Meta } from '../api.ts';
import { whatToSay } from '../help.ts';
import { meta, toast } from '../store.ts';

/** What a daemon says of itself beside what every one always said: where support is asked for, and where it runs from. One from before says neither. */
export type Told = Meta & { support?: string; runs_from?: string };

// The system of the device the daemon is on, asked once it is first needed: what is copied says it.
let system: Promise<{ os: string; arch: string } | null> | null = null;
export const readSystem = () => (system ??= api.fleet().then((fleet) => fleet.device.resources, () => null));

/** Puts text on the clipboard: the browser's own way, and where a page is not let use that (one served in the clear from another machine) the older one. */
async function copied(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    /* refused: the older way is tried */
  }
  const box = document.createElement('textarea');
  box.value = text;
  box.setAttribute('readonly', '');
  box.style.cssText = 'position:fixed;left:-9999px;top:0;opacity:0';
  document.body.append(box);
  box.select();
  let done = false;
  try {
    done = document.execCommand('copy');
  } catch {
    done = false;
  }
  box.remove();
  return done;
}

/** What somebody would say in a report, as System › Version and the page about the program show it. */
export async function reportText(): Promise<string> {
  const told = meta.value as Told | null;
  const device = await readSystem();
  return whatToSay({ name: told?.name, version: told?.version, build: told?.client_build, runsFrom: told?.runs_from, os: device?.os, arch: device?.arch, browser: navigator.userAgent });
}

/** Puts what to say in a report on the clipboard, and says whether it could. */
export async function copyWhatToSay(): Promise<void> {
  const text = await reportText();
  if (await copied(text)) toast('Copied. Paste it into what you report.');
  else toast('It could not be copied here.', true);
}
