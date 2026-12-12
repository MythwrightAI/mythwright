// What the Pipelines page makes (card 1100): its table's New, and the same lines in its gear's panel. A pipeline that
// fills a table, one that keeps a table to its last days (card 887), Smart connect, and the ready-made Builds, tests and deploys where they are not on (filled from what
// `measure` says, `measuring.tsx`). Once on, they are rows of the table like any other pipeline, with its row's
// actions; no switch stands in the page's head (the owner, 2026-12-07: "we should just see a table with actions").
// Telemetry is no pipeline a person makes but something the project has (card 1191): it is set up in the panel's
// Telemetry (`telemetry.tsx`), and New says nothing of it.

import type { ComponentChildren } from 'preact';
import { attempt, toast } from '../store.ts';
import { smartConnect } from './connect.tsx';
import { NEW_RETENTION, editContract } from './fills.tsx';
import { MEASURING, measuringOn, switchMeasuring } from './measuring.tsx';
import type { Measuring } from './measuring.tsx';
import { offer } from './rowmenu.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';
import type { Telemetry } from '../telemetry.ts';

/** What the page knows of its ready-made pipelines: Builds, tests and deploys, and its Telemetry. */
export interface Ready {
  measuring: Measuring | null;
  telemetry: Telemetry | null;
}

/** One thing the page makes: its words, a few words under them, its mark, and what it does. */
export interface Made {
  label: string;
  under?: string;
  mark: ComponentChildren;
  act: () => void;
}

/** Switches the ready-made Builds, Test runs and Deploys on, saying what was made. */
async function measure(project: string): Promise<void> {
  const now = await attempt(() => switchMeasuring(project, true));
  if (now) toast('Builds, Test runs and Deploys are on: each is filled from what measure says of the project.');
}

/** What the page makes, in order: the ready-made ones only where they are not on. */
export function madeHere(project: string, ready: Ready): Made[] {
  const made: Made[] = [
    { label: 'New pipeline that fills a table', mark: signs.plus(), act: () => editContract(project, null) },
    { label: `${NEW_RETENTION}…`, under: 'Rows past so many days go to the Trash, on a timer or at a time of day', mark: signs.plus(), act: () => editContract(project, null, { kind: 'retain' }) },
    { label: 'Smart connect…', mark: signs.pipeline(), act: () => smartConnect(project) },
  ];
  if (ready.measuring && !measuringOn(ready.measuring)) {
    made.push({ label: MEASURING, under: 'Builds, Test runs and Deploys, filled from what measure says, each with its charts', mark: signs.pipeline(), act: () => void measure(project) });
  }
  return made;
}

/** The table's New: a menu of what the page makes, under the button pressed. */
export function newMenu(from: HTMLElement, project: string, ready: Ready): void {
  const box = from.getBoundingClientRect();
  const items: Offered[] = madeHere(project, ready).map((one, at) => ({ label: one.label, under: one.under, mark: one.mark, act: one.act, apart: at === 3 }));
  offer({ x: Math.max(8, Math.min(box.left, innerWidth - 300)), y: box.bottom + 4 }, items, { from, label: 'New pipeline', wide: 280 });
}
